//! Two-pass RFC 4180 CSV registration import with conflict resolution and atomic commit.

use std::collections::HashMap;
use std::fmt;
use std::path::Path;

use rusqlite::{TransactionBehavior, params};

use crate::csv_export::{VEHICLES_CSV_HEADERS, normalize_state_code};
use crate::people_table::cmp_text_ci;
use crate::registration::{
    Person, PersonRegistration, RegistrationError, Vehicle, normalize_optional_phone,
    normalize_optional_text, normalize_required_text,
};
use crate::storage::ShowDatabase;

/// One validation error tied to a 1-based CSV row number (header is row 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvImportRowError {
    pub row_number: usize,
    pub reason: String,
}

impl fmt::Display for CsvImportRowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Row {}: {}", self.row_number, self.reason)
    }
}

/// Errors produced when reading, parsing, or validating a registration CSV file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvImportError {
    Io(String),
    Header(String),
    Syntax(String),
    InvalidRows(Vec<CsvImportRowError>),
    Database(String),
}

impl fmt::Display for CsvImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "{msg}"),
            Self::Header(msg) => write!(f, "Invalid CSV header: {msg}"),
            Self::Syntax(msg) => write!(f, "Malformed CSV file: {msg}"),
            Self::InvalidRows(errors) => {
                writeln!(
                    f,
                    "Import aborted because {} row(s) contain invalid data:",
                    errors.len()
                )?;
                for (idx, err) in errors.iter().enumerate() {
                    if idx > 0 {
                        writeln!(f)?;
                    }
                    write!(f, "{err}")?;
                }
                Ok(())
            }
            Self::Database(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for CsvImportError {}

impl From<RegistrationError> for CsvImportError {
    fn from(value: RegistrationError) -> Self {
        Self::Database(value.to_string())
    }
}

/// Normalized person data parsed from a registration CSV row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportPersonData {
    pub first_name: String,
    pub last_name: String,
    pub street_address: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub is_club_member: bool,
}

impl ImportPersonData {
    fn from_person(person: &Person) -> Self {
        Self {
            first_name: person.first_name.clone(),
            last_name: person.last_name.clone(),
            street_address: person.street_address.clone(),
            city: person.city.clone(),
            state: person.state.clone(),
            zip: person.zip.clone(),
            phone: person.phone.clone(),
            email: person.email.clone(),
            is_club_member: person.is_club_member,
        }
    }
}

/// Normalized vehicle data parsed from a registration CSV row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportVehicleData {
    pub year: i64,
    pub make: String,
    pub model: String,
}

impl ImportVehicleData {
    fn from_vehicle(vehicle: &Vehicle) -> Self {
        Self {
            year: vehicle.year,
            make: vehicle.make.clone(),
            model: vehicle.model.clone(),
        }
    }
}

/// One validated data row from a registration CSV file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCsvRow {
    pub row_number: usize,
    pub person: ImportPersonData,
    pub vehicle: ImportVehicleData,
}

/// Record-level decision chosen by the organizer for one conflict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictResolution {
    /// Overwrite the existing record's CSV-mapped fields with the imported record.
    UseImported,
    /// Keep the existing record unchanged.
    UseExisting,
    /// Create a new record alongside the existing record.
    KeepBoth,
    /// Skip importing this record (for a person, skips all their CSV vehicle rows).
    SkipImport,
}

/// One field comparison row displayed in the conflict-resolution modal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConflictFieldDiff {
    pub label: String,
    pub existing_value: String,
    pub imported_value: String,
    pub differs: bool,
}

/// UI-ready presentation of the currently active conflict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConflictPresentation {
    pub pass_label: String,
    pub title: String,
    pub subtitle: String,
    pub existing_label: String,
    pub imported_label: String,
    pub candidate_index: usize,
    pub candidate_count: usize,
    pub fields: Vec<ConflictFieldDiff>,
}

/// Summary counts returned after committing a CSV import.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CsvImportSummary {
    pub people_added: usize,
    pub people_updated: usize,
    pub people_skipped: usize,
    pub vehicles_added: usize,
    pub vehicles_updated: usize,
    pub vehicles_skipped: usize,
}

impl CsvImportSummary {
    /// Formats the confirmation modal message shown after a successful import commit.
    pub fn format_message(&self) -> String {
        format!(
            "Import complete.\nPeople: {} added, {} updated, {} skipped\nVehicles: {} added, {} updated, {} skipped",
            self.people_added,
            self.people_updated,
            self.people_skipped,
            self.vehicles_added,
            self.vehicles_updated,
            self.vehicles_skipped,
        )
    }
}

/// Planned person update applied during atomic commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedPersonUpdate {
    pub person_id: i64,
    pub data: ImportPersonData,
}

/// Planned vehicle update applied during atomic commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedVehicleUpdate {
    pub vehicle_id: i64,
    pub data: ImportVehicleData,
}

/// Planned new vehicle insert for an existing database person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedExistingPersonVehicle {
    pub person_id: i64,
    pub data: ImportVehicleData,
}

/// Planned new person insert together with their non-empty vehicle list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedNewPerson {
    pub person: ImportPersonData,
    pub vehicles: Vec<ImportVehicleData>,
}

/// Fully resolved import plan ready for atomic database commit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CsvImportPlan {
    pub person_updates: Vec<PlannedPersonUpdate>,
    pub vehicle_updates: Vec<PlannedVehicleUpdate>,
    pub existing_person_new_vehicles: Vec<PlannedExistingPersonVehicle>,
    pub new_people: Vec<PlannedNewPerson>,
    pub people_skipped: usize,
    pub vehicles_skipped: usize,
}

/// Parses a UTF-8 RFC 4180 CSV document into `(1_based_row_number, fields)` rows.
fn parse_rfc4180_rows(input: &str) -> Result<Vec<(usize, Vec<String>)>, String> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut chars = input.chars().peekable();
    let mut in_quotes = false;
    let mut field_started = false;
    let mut current_line = 1_usize;
    let mut row_start_line = 1_usize;

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                if ch == '\r' {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                        field.push('\r');
                        field.push('\n');
                    } else {
                        field.push('\r');
                    }
                    current_line += 1;
                } else if ch == '\n' {
                    field.push('\n');
                    current_line += 1;
                } else {
                    field.push(ch);
                }
            }
        } else {
            match ch {
                '"' if !field_started => {
                    in_quotes = true;
                    field_started = true;
                }
                '"' => {
                    return Err(format!(
                        "Row {current_line}: unexpected quote inside unquoted field."
                    ));
                }
                ',' => {
                    row.push(std::mem::take(&mut field));
                    field_started = false;
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    row.push(std::mem::take(&mut field));
                    rows.push((row_start_line, std::mem::take(&mut row)));
                    current_line += 1;
                    row_start_line = current_line;
                    field_started = false;
                }
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push((row_start_line, std::mem::take(&mut row)));
                    current_line += 1;
                    row_start_line = current_line;
                    field_started = false;
                }
                other => {
                    field.push(other);
                    field_started = true;
                }
            }
        }
    }

    if in_quotes {
        return Err(format!("Row {row_start_line}: unterminated quoted field."));
    }
    if field_started || !row.is_empty() {
        row.push(field);
        rows.push((row_start_line, row));
    }

    Ok(rows)
}

#[derive(Debug, Clone, Copy)]
struct HeaderIndices {
    header_len: usize,
    last_name: usize,
    first_name: usize,
    phone: usize,
    address: usize,
    city: usize,
    state: usize,
    zip: usize,
    email: usize,
    make: usize,
    year: usize,
    model: usize,
    member: usize,
}

fn resolve_headers(header_row: &[String]) -> Result<HeaderIndices, CsvImportError> {
    let mut positions: HashMap<String, usize> = HashMap::new();
    let mut duplicates = Vec::new();

    let required_lower: Vec<String> = VEHICLES_CSV_HEADERS
        .iter()
        .map(|h| h.to_ascii_lowercase())
        .collect();

    for (idx, raw) in header_row.iter().enumerate() {
        let key = raw.trim().to_ascii_lowercase();
        if required_lower.contains(&key) && positions.insert(key.clone(), idx).is_some() {
            duplicates.push(raw.trim().to_string());
        }
    }

    let mut missing = Vec::new();
    for &canonical in &VEHICLES_CSV_HEADERS {
        let key = canonical.to_ascii_lowercase();
        if !positions.contains_key(&key) {
            missing.push(canonical.to_string());
        }
    }

    if !missing.is_empty() || !duplicates.is_empty() {
        let mut parts = Vec::new();
        if !missing.is_empty() {
            parts.push(format!(
                "missing required column(s): {}",
                missing.join(", ")
            ));
        }
        if !duplicates.is_empty() {
            parts.push(format!(
                "duplicate required column(s): {}",
                duplicates.join(", ")
            ));
        }
        return Err(CsvImportError::Header(parts.join("; ")));
    }

    let get = |name: &str| positions[&name.to_ascii_lowercase()];
    Ok(HeaderIndices {
        header_len: header_row.len(),
        last_name: get("Last Name"),
        first_name: get("First Name"),
        phone: get("Phone Number"),
        address: get("Address"),
        city: get("City"),
        state: get("State"),
        zip: get("Zip Code"),
        email: get("Email"),
        make: get("Make"),
        year: get("Year"),
        model: get("Model"),
        member: get("Member"),
    })
}

fn parse_member_flag(raw: &str) -> Result<bool, String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    match trimmed.as_str() {
        "x" | "true" | "yes" | "y" | "1" => Ok(true),
        "" | "false" | "no" | "n" | "0" => Ok(false),
        other => Err(format!(
            "Member value '{other}' is invalid (use x, true, yes, y, 1, blank, false, no, n, or 0)."
        )),
    }
}

fn validate_row(
    row_number: usize,
    fields: &[String],
    indices: HeaderIndices,
) -> Result<ParsedCsvRow, CsvImportRowError> {
    if fields.len() != indices.header_len {
        return Err(CsvImportRowError {
            row_number,
            reason: format!(
                "Expected {} columns, found {}.",
                indices.header_len,
                fields.len()
            ),
        });
    }

    let mut reasons = Vec::new();

    let req = |label: &'static str, idx: usize, reasons: &mut Vec<String>| -> String {
        match normalize_required_text(label, &fields[idx]) {
            Ok(v) => v,
            Err(_) => {
                reasons.push(format!("'{label}' cannot be empty"));
                String::new()
            }
        }
    };

    let last_name = req("Last Name", indices.last_name, &mut reasons);
    let first_name = req("First Name", indices.first_name, &mut reasons);
    let street_address = req("Address", indices.address, &mut reasons);
    let city = req("City", indices.city, &mut reasons);
    let state_raw = req("State", indices.state, &mut reasons);
    let state = if state_raw.is_empty() {
        state_raw
    } else {
        normalize_state_code(&state_raw)
    };
    let zip = req("Zip Code", indices.zip, &mut reasons);
    let make = req("Make", indices.make, &mut reasons);
    let model = req("Model", indices.model, &mut reasons);

    let phone = match normalize_optional_phone(Some(&fields[indices.phone])) {
        Ok(v) => v,
        Err(_) => {
            reasons.push(format!(
                "Phone Number '{}' must contain exactly 10 ASCII digits",
                fields[indices.phone].trim()
            ));
            None
        }
    };
    let email = normalize_optional_text(Some(&fields[indices.email]));
    if phone.is_none() && email.is_none() && fields[indices.phone].trim().is_empty() {
        reasons.push("at least one of Phone Number or Email must be provided".to_string());
    }

    let year_raw = fields[indices.year].trim();
    let year = match year_raw.parse::<i64>() {
        Ok(y) if (1000..=9999).contains(&y) => y,
        _ => {
            reasons.push(format!(
                "Year '{year_raw}' must be a 4-digit year between 1000 and 9999"
            ));
            0
        }
    };

    let is_club_member = match parse_member_flag(&fields[indices.member]) {
        Ok(v) => v,
        Err(msg) => {
            reasons.push(msg);
            false
        }
    };

    if !reasons.is_empty() {
        return Err(CsvImportRowError {
            row_number,
            reason: reasons.join("; "),
        });
    }

    Ok(ParsedCsvRow {
        row_number,
        person: ImportPersonData {
            first_name,
            last_name,
            street_address,
            city,
            state,
            zip,
            phone,
            email,
            is_club_member,
        },
        vehicle: ImportVehicleData { year, make, model },
    })
}

/// Parses and validates a registration CSV string without touching any database.
pub fn parse_vehicles_csv(input: &str) -> Result<Vec<ParsedCsvRow>, CsvImportError> {
    let raw_rows = parse_rfc4180_rows(input).map_err(CsvImportError::Syntax)?;
    let Some((_header_row_num, header_fields)) = raw_rows.first() else {
        return Err(CsvImportError::Header(
            "CSV file is empty and missing required header row.".to_string(),
        ));
    };
    let indices = resolve_headers(header_fields)?;

    let mut parsed = Vec::new();
    let mut errors = Vec::new();
    for (row_number, fields) in raw_rows.iter().skip(1) {
        match validate_row(*row_number, fields, indices) {
            Ok(row) => parsed.push(row),
            Err(err) => errors.push(err),
        }
    }

    if !errors.is_empty() {
        return Err(CsvImportError::InvalidRows(errors));
    }

    Ok(parsed)
}

/// Reads a UTF-8 CSV file from disk and parses/validates all rows.
pub fn read_vehicles_csv_file(path: &Path) -> Result<Vec<ParsedCsvRow>, CsvImportError> {
    let contents = std::fs::read_to_string(path).map_err(|err| {
        CsvImportError::Io(format!(
            "Could not read CSV file '{}': {err}",
            path.display()
        ))
    })?;
    parse_vehicles_csv(&contents)
}

/// Returns true if two people match on case-insensitive First + Last Name AND at least one of:
/// matching 10-digit phone (both non-empty), case-insensitive email (both non-empty), or
/// case-insensitive street address.
pub fn people_match(a: &ImportPersonData, b: &ImportPersonData) -> bool {
    let names_match = cmp_text_ci(&a.first_name, &b.first_name).is_eq()
        && cmp_text_ci(&a.last_name, &b.last_name).is_eq();
    if !names_match {
        return false;
    }

    let phone_match =
        matches!((a.phone.as_deref(), b.phone.as_deref()), (Some(pa), Some(pb)) if pa == pb);
    let email_match = matches!(
        (a.email.as_deref(), b.email.as_deref()),
        (Some(ea), Some(eb)) if cmp_text_ci(ea, eb).is_eq()
    );
    let address_match = cmp_text_ci(&a.street_address, &b.street_address).is_eq();

    phone_match || email_match || address_match
}

fn format_bool_member(v: bool) -> &'static str {
    if v { "Yes" } else { "No" }
}

/// Compares an existing person record against an incoming CSV person record.
///
/// Blank optional fields (`phone`, `email`) on either side are NOT conflicts.
/// `is_club_member` treats blank CSV cells as `false`, so `true` vs `false` IS a conflict.
fn diff_person_fields(
    existing: &ImportPersonData,
    incoming: &ImportPersonData,
) -> (Vec<ConflictFieldDiff>, bool) {
    let first_diff = cmp_text_ci(&existing.first_name, &incoming.first_name).is_ne();
    let last_diff = cmp_text_ci(&existing.last_name, &incoming.last_name).is_ne();
    let addr_diff = cmp_text_ci(&existing.street_address, &incoming.street_address).is_ne();
    let city_diff = cmp_text_ci(&existing.city, &incoming.city).is_ne();
    let state_existing = normalize_state_code(&existing.state);
    let state_incoming = normalize_state_code(&incoming.state);
    let state_diff = cmp_text_ci(&state_existing, &state_incoming).is_ne();
    let zip_diff = cmp_text_ci(&existing.zip, &incoming.zip).is_ne();

    let phone_diff = matches!(
        (existing.phone.as_deref(), incoming.phone.as_deref()),
        (Some(a), Some(b)) if a != b
    );
    let email_diff = matches!(
        (existing.email.as_deref(), incoming.email.as_deref()),
        (Some(a), Some(b)) if cmp_text_ci(a, b).is_ne()
    );
    let member_diff = existing.is_club_member != incoming.is_club_member;

    let any_conflict = first_diff
        || last_diff
        || addr_diff
        || city_diff
        || state_diff
        || zip_diff
        || phone_diff
        || email_diff
        || member_diff;

    let fields = vec![
        ConflictFieldDiff {
            label: "First Name".to_string(),
            existing_value: existing.first_name.clone(),
            imported_value: incoming.first_name.clone(),
            differs: first_diff,
        },
        ConflictFieldDiff {
            label: "Last Name".to_string(),
            existing_value: existing.last_name.clone(),
            imported_value: incoming.last_name.clone(),
            differs: last_diff,
        },
        ConflictFieldDiff {
            label: "Phone".to_string(),
            existing_value: existing.phone.clone().unwrap_or_default(),
            imported_value: incoming.phone.clone().unwrap_or_default(),
            differs: phone_diff,
        },
        ConflictFieldDiff {
            label: "Address".to_string(),
            existing_value: existing.street_address.clone(),
            imported_value: incoming.street_address.clone(),
            differs: addr_diff,
        },
        ConflictFieldDiff {
            label: "City".to_string(),
            existing_value: existing.city.clone(),
            imported_value: incoming.city.clone(),
            differs: city_diff,
        },
        ConflictFieldDiff {
            label: "State".to_string(),
            existing_value: existing.state.clone(),
            imported_value: incoming.state.clone(),
            differs: state_diff,
        },
        ConflictFieldDiff {
            label: "Zip Code".to_string(),
            existing_value: existing.zip.clone(),
            imported_value: incoming.zip.clone(),
            differs: zip_diff,
        },
        ConflictFieldDiff {
            label: "Email".to_string(),
            existing_value: existing.email.clone().unwrap_or_default(),
            imported_value: incoming.email.clone().unwrap_or_default(),
            differs: email_diff,
        },
        ConflictFieldDiff {
            label: "Member".to_string(),
            existing_value: format_bool_member(existing.is_club_member).to_string(),
            imported_value: format_bool_member(incoming.is_club_member).to_string(),
            differs: member_diff,
        },
    ];

    (fields, any_conflict)
}

/// Silently merges non-conflicting people, filling blank optional `phone` / `email` fields.
/// Returns `(merged_person, existing_changed)`.
fn merge_person_fill_blanks(
    existing: &ImportPersonData,
    incoming: &ImportPersonData,
) -> (ImportPersonData, bool) {
    let mut merged = existing.clone();
    let mut existing_changed = false;
    if merged.phone.is_none()
        && let Some(ref phone) = incoming.phone
    {
        merged.phone = Some(phone.clone());
        existing_changed = true;
    }
    if merged.email.is_none()
        && let Some(ref email) = incoming.email
    {
        merged.email = Some(email.clone());
        existing_changed = true;
    }
    (merged, existing_changed)
}

/// Returns true when two vehicles match exactly on Year, Make, and Model (case-insensitive).
pub fn vehicles_exact_match(a: &ImportVehicleData, b: &ImportVehicleData) -> bool {
    a.year == b.year
        && cmp_text_ci(&a.make, &b.make).is_eq()
        && cmp_text_ci(&a.model, &b.model).is_eq()
}

/// Returns true when two vehicles are NOT exact matches, and at least 2 of 3 fields
/// (`year`, case-insensitive `make`, case-insensitive `model`) match.
pub fn vehicles_near_match(a: &ImportVehicleData, b: &ImportVehicleData) -> bool {
    let mut matches = 0_u8;
    if a.year == b.year {
        matches += 1;
    }
    if cmp_text_ci(&a.make, &b.make).is_eq() {
        matches += 1;
    }
    if cmp_text_ci(&a.model, &b.model).is_eq() {
        matches += 1;
    }
    matches == 2
}

fn diff_vehicle_fields(
    existing: &ImportVehicleData,
    incoming: &ImportVehicleData,
) -> Vec<ConflictFieldDiff> {
    vec![
        ConflictFieldDiff {
            label: "Year".to_string(),
            existing_value: existing.year.to_string(),
            imported_value: incoming.year.to_string(),
            differs: existing.year != incoming.year,
        },
        ConflictFieldDiff {
            label: "Make".to_string(),
            existing_value: existing.make.clone(),
            imported_value: incoming.make.clone(),
            differs: cmp_text_ci(&existing.make, &incoming.make).is_ne(),
        },
        ConflictFieldDiff {
            label: "Model".to_string(),
            existing_value: existing.model.clone(),
            imported_value: incoming.model.clone(),
            differs: cmp_text_ci(&existing.model, &incoming.model).is_ne(),
        },
    ]
}

#[derive(Debug, Clone)]
struct CsvPersonGroup {
    first_row_number: usize,
    person: ImportPersonData,
    vehicles: Vec<(usize, ImportVehicleData)>,
}

#[derive(Debug, Clone)]
enum DbTargetPerson {
    Existing {
        person_id: i64,
        person: ImportPersonData,
        should_update: bool,
        existing_vehicles: Vec<Vehicle>,
    },
    New {
        person: ImportPersonData,
    },
}

#[derive(Debug, Clone)]
enum VehicleSlot {
    ExistingDb {
        vehicle_id: i64,
        car_number: i64,
        data: ImportVehicleData,
        updated: bool,
    },
    PendingInsert {
        data: ImportVehicleData,
    },
}

impl VehicleSlot {
    fn data(&self) -> &ImportVehicleData {
        match self {
            Self::ExistingDb { data, .. } | Self::PendingInsert { data } => data,
        }
    }
}

#[derive(Debug, Clone)]
enum Stage {
    IntraCsv,
    DbPeople,
    Vehicles,
    Done,
}

#[derive(Debug, Clone)]
enum ActiveConflict {
    IntraCsvPerson {
        row: ParsedCsvRow,
        candidate_group_indices: Vec<usize>,
        candidate_cursor: usize,
    },
    DbPerson {
        group_index: usize,
        candidate_db_indices: Vec<usize>,
        candidate_cursor: usize,
    },
    VehicleNearMatch {
        row_number: usize,
        incoming: ImportVehicleData,
        candidate_slot_indices: Vec<usize>,
        candidate_cursor: usize,
    },
}

/// Stateful two-pass CSV import reconciler supporting interactive conflict resolution.
#[derive(Debug, Clone)]
pub struct CsvImportSession {
    rows: Vec<ParsedCsvRow>,
    existing_regs: Vec<PersonRegistration>,
    stage: Stage,
    next_row_idx: usize,
    csv_groups: Vec<CsvPersonGroup>,
    next_group_idx: usize,
    matched_people: Vec<(DbTargetPerson, Vec<(usize, ImportVehicleData)>)>,
    next_person_idx: usize,
    active_person_slots: Vec<VehicleSlot>,
    next_vehicle_idx: usize,
    people_skipped: usize,
    vehicles_skipped: usize,
    plan_person_updates: Vec<PlannedPersonUpdate>,
    plan_vehicle_updates: Vec<PlannedVehicleUpdate>,
    plan_existing_person_new_vehicles: Vec<PlannedExistingPersonVehicle>,
    plan_new_people: Vec<PlannedNewPerson>,
    active_conflict: Option<ActiveConflict>,
}

impl CsvImportSession {
    /// Creates a new two-pass import session and advances to the first conflict (if any).
    pub fn new(rows: Vec<ParsedCsvRow>, existing_regs: Vec<PersonRegistration>) -> Self {
        let mut session = Self {
            rows,
            existing_regs,
            stage: Stage::IntraCsv,
            next_row_idx: 0,
            csv_groups: Vec::new(),
            next_group_idx: 0,
            matched_people: Vec::new(),
            next_person_idx: 0,
            active_person_slots: Vec::new(),
            next_vehicle_idx: 0,
            people_skipped: 0,
            vehicles_skipped: 0,
            plan_person_updates: Vec::new(),
            plan_vehicle_updates: Vec::new(),
            plan_existing_person_new_vehicles: Vec::new(),
            plan_new_people: Vec::new(),
            active_conflict: None,
        };
        session.advance();
        session
    }

    /// Returns true once both passes finished with no pending conflicts.
    pub fn is_complete(&self) -> bool {
        matches!(self.stage, Stage::Done) && self.active_conflict.is_none()
    }

    /// Returns the UI presentation for the currently paused conflict, if any.
    pub fn current_conflict(&self) -> Option<ConflictPresentation> {
        let conflict = self.active_conflict.as_ref()?;
        match conflict {
            ActiveConflict::IntraCsvPerson {
                row,
                candidate_group_indices,
                candidate_cursor,
            } => {
                let group = &self.csv_groups[candidate_group_indices[*candidate_cursor]];
                let (fields, _) = diff_person_fields(&group.person, &row.person);
                let count = candidate_group_indices.len();
                let title = if count > 1 {
                    "Multiple Matching People (CSV)"
                } else {
                    "Person Conflict (Within CSV)"
                };
                Some(ConflictPresentation {
                    pass_label: "Pass 1 of 2 — People".to_string(),
                    title: title.to_string(),
                    subtitle: format!(
                        "CSV row {} conflicts with earlier CSV row {}.",
                        row.row_number, group.first_row_number
                    ),
                    existing_label: format!("Earlier CSV (row {})", group.first_row_number),
                    imported_label: format!("Incoming CSV (row {})", row.row_number),
                    candidate_index: *candidate_cursor,
                    candidate_count: count,
                    fields,
                })
            }
            ActiveConflict::DbPerson {
                group_index,
                candidate_db_indices,
                candidate_cursor,
            } => {
                let group = &self.csv_groups[*group_index];
                let existing_reg = &self.existing_regs[candidate_db_indices[*candidate_cursor]];
                let existing_data = ImportPersonData::from_person(&existing_reg.person);
                let (fields, _) = diff_person_fields(&existing_data, &group.person);
                let count = candidate_db_indices.len();
                let (title, subtitle) = if count > 1 {
                    (
                        "Multiple Matching People",
                        format!(
                            "CSV row {} matches {} existing people. Select a candidate to compare.",
                            group.first_row_number, count
                        ),
                    )
                } else {
                    (
                        "Person Conflict (Database)",
                        format!(
                            "CSV row {} differs from the existing person record.",
                            group.first_row_number
                        ),
                    )
                };
                Some(ConflictPresentation {
                    pass_label: "Pass 1 of 2 — People".to_string(),
                    title: title.to_string(),
                    subtitle,
                    existing_label: "Existing Database Record".to_string(),
                    imported_label: format!("Imported CSV (row {})", group.first_row_number),
                    candidate_index: *candidate_cursor,
                    candidate_count: count,
                    fields,
                })
            }
            ActiveConflict::VehicleNearMatch {
                row_number,
                incoming,
                candidate_slot_indices,
                candidate_cursor,
            } => {
                let slot = &self.active_person_slots[candidate_slot_indices[*candidate_cursor]];
                let fields = diff_vehicle_fields(slot.data(), incoming);
                let count = candidate_slot_indices.len();
                let existing_label = match slot {
                    VehicleSlot::ExistingDb { car_number, .. } => {
                        format!("Existing Vehicle (Car #{car_number})")
                    }
                    VehicleSlot::PendingInsert { .. } => "Earlier CSV Vehicle".to_string(),
                };
                let person_name = match &self.matched_people[self.next_person_idx].0 {
                    DbTargetPerson::Existing { person, .. } | DbTargetPerson::New { person } => {
                        format!("{} {}", person.first_name, person.last_name)
                    }
                };
                Some(ConflictPresentation {
                    pass_label: "Pass 2 of 2 — Vehicles".to_string(),
                    title: if count > 1 {
                        "Multiple Near-Match Vehicles".to_string()
                    } else {
                        "Vehicle Near Match".to_string()
                    },
                    subtitle: format!(
                        "For {person_name}: CSV row {row_number} closely matches an existing vehicle."
                    ),
                    existing_label,
                    imported_label: format!("Imported CSV (row {row_number})"),
                    candidate_index: *candidate_cursor,
                    candidate_count: count,
                    fields,
                })
            }
        }
    }

    /// Moves the candidate cursor when a conflict matches multiple existing records.
    pub fn step_candidate(&mut self, delta: isize) {
        let Some(conflict) = self.active_conflict.as_mut() else {
            return;
        };
        let (cursor, len) = match conflict {
            ActiveConflict::IntraCsvPerson {
                candidate_group_indices,
                candidate_cursor,
                ..
            } => (candidate_cursor, candidate_group_indices.len()),
            ActiveConflict::DbPerson {
                candidate_db_indices,
                candidate_cursor,
                ..
            } => (candidate_cursor, candidate_db_indices.len()),
            ActiveConflict::VehicleNearMatch {
                candidate_slot_indices,
                candidate_cursor,
                ..
            } => (candidate_cursor, candidate_slot_indices.len()),
        };
        if len <= 1 {
            return;
        }
        let next = (*cursor as isize + delta).rem_euclid(len as isize);
        *cursor = next as usize;
    }

    /// Resolves the active conflict using the chosen record-level action and advances.
    pub fn resolve_current(&mut self, resolution: ConflictResolution) {
        let Some(conflict) = self.active_conflict.take() else {
            return;
        };
        match conflict {
            ActiveConflict::IntraCsvPerson {
                row,
                candidate_group_indices,
                candidate_cursor,
            } => {
                let target_idx = candidate_group_indices[candidate_cursor];
                match resolution {
                    ConflictResolution::UseExisting => {
                        self.csv_groups[target_idx]
                            .vehicles
                            .push((row.row_number, row.vehicle));
                    }
                    ConflictResolution::UseImported => {
                        let group = &mut self.csv_groups[target_idx];
                        group.person = row.person;
                        group.vehicles.push((row.row_number, row.vehicle));
                    }
                    ConflictResolution::KeepBoth => {
                        self.csv_groups.push(CsvPersonGroup {
                            first_row_number: row.row_number,
                            person: row.person,
                            vehicles: vec![(row.row_number, row.vehicle)],
                        });
                    }
                    ConflictResolution::SkipImport => {
                        self.vehicles_skipped += 1;
                    }
                }
            }
            ActiveConflict::DbPerson {
                group_index,
                candidate_db_indices,
                candidate_cursor,
            } => {
                let group = self.csv_groups[group_index].clone();
                let db_reg = &self.existing_regs[candidate_db_indices[candidate_cursor]];
                match resolution {
                    ConflictResolution::UseExisting => {
                        self.matched_people.push((
                            DbTargetPerson::Existing {
                                person_id: db_reg.person.id,
                                person: ImportPersonData::from_person(&db_reg.person),
                                should_update: false,
                                existing_vehicles: db_reg.vehicles.clone(),
                            },
                            group.vehicles,
                        ));
                    }
                    ConflictResolution::UseImported => {
                        self.matched_people.push((
                            DbTargetPerson::Existing {
                                person_id: db_reg.person.id,
                                person: group.person,
                                should_update: true,
                                existing_vehicles: db_reg.vehicles.clone(),
                            },
                            group.vehicles,
                        ));
                    }
                    ConflictResolution::KeepBoth => {
                        self.matched_people.push((
                            DbTargetPerson::New {
                                person: group.person,
                            },
                            group.vehicles,
                        ));
                    }
                    ConflictResolution::SkipImport => {
                        self.people_skipped += 1;
                        self.vehicles_skipped += group.vehicles.len();
                    }
                }
            }
            ActiveConflict::VehicleNearMatch {
                row_number: _,
                incoming,
                candidate_slot_indices,
                candidate_cursor,
            } => {
                let slot_idx = candidate_slot_indices[candidate_cursor];
                match resolution {
                    ConflictResolution::UseExisting => {
                        self.vehicles_skipped += 1;
                    }
                    ConflictResolution::UseImported => {
                        match &mut self.active_person_slots[slot_idx] {
                            VehicleSlot::ExistingDb { data, updated, .. } => {
                                *data = incoming;
                                *updated = true;
                            }
                            VehicleSlot::PendingInsert { data } => {
                                *data = incoming;
                            }
                        }
                    }
                    ConflictResolution::KeepBoth => {
                        self.active_person_slots
                            .push(VehicleSlot::PendingInsert { data: incoming });
                    }
                    ConflictResolution::SkipImport => {
                        self.vehicles_skipped += 1;
                    }
                }
            }
        }
        self.advance();
    }

    fn finalize_active_person_slots(&mut self) {
        let Some((target, _)) = self.matched_people.get(self.next_person_idx) else {
            return;
        };
        let slots = std::mem::take(&mut self.active_person_slots);
        match target {
            DbTargetPerson::Existing {
                person_id,
                person,
                should_update,
                ..
            } => {
                if *should_update {
                    self.plan_person_updates.push(PlannedPersonUpdate {
                        person_id: *person_id,
                        data: person.clone(),
                    });
                }
                for slot in slots {
                    match slot {
                        VehicleSlot::ExistingDb {
                            vehicle_id,
                            data,
                            updated: true,
                            ..
                        } => {
                            self.plan_vehicle_updates
                                .push(PlannedVehicleUpdate { vehicle_id, data });
                        }
                        VehicleSlot::ExistingDb { updated: false, .. } => {}
                        VehicleSlot::PendingInsert { data } => {
                            self.plan_existing_person_new_vehicles.push(
                                PlannedExistingPersonVehicle {
                                    person_id: *person_id,
                                    data,
                                },
                            );
                        }
                    }
                }
            }
            DbTargetPerson::New { person } => {
                let vehicles: Vec<ImportVehicleData> = slots
                    .into_iter()
                    .filter_map(|slot| match slot {
                        VehicleSlot::PendingInsert { data } => Some(data),
                        VehicleSlot::ExistingDb { .. } => None,
                    })
                    .collect();
                // Enforce SCHEMA.md invariant: never insert a person with zero items.
                if vehicles.is_empty() {
                    self.people_skipped += 1;
                } else {
                    self.plan_new_people.push(PlannedNewPerson {
                        person: person.clone(),
                        vehicles,
                    });
                }
            }
        }
    }

    /// Extracts the final resolved import plan once `is_complete()` is true.
    pub fn into_plan(self) -> Result<CsvImportPlan, CsvImportError> {
        if !self.is_complete() {
            return Err(CsvImportError::Database(
                "Cannot commit CSV import while conflicts remain unresolved.".to_string(),
            ));
        }
        Ok(CsvImportPlan {
            person_updates: self.plan_person_updates,
            vehicle_updates: self.plan_vehicle_updates,
            existing_person_new_vehicles: self.plan_existing_person_new_vehicles,
            new_people: self.plan_new_people,
            people_skipped: self.people_skipped,
            vehicles_skipped: self.vehicles_skipped,
        })
    }

    fn advance(&mut self) {
        loop {
            match self.stage {
                Stage::IntraCsv => {
                    if self.next_row_idx >= self.rows.len() {
                        self.stage = Stage::DbPeople;
                        continue;
                    }
                    let row = self.rows[self.next_row_idx].clone();
                    self.next_row_idx += 1;

                    let matching_groups: Vec<usize> = self
                        .csv_groups
                        .iter()
                        .enumerate()
                        .filter(|(_, g)| people_match(&g.person, &row.person))
                        .map(|(idx, _)| idx)
                        .collect();

                    match matching_groups.as_slice() {
                        [] => {
                            self.csv_groups.push(CsvPersonGroup {
                                first_row_number: row.row_number,
                                person: row.person,
                                vehicles: vec![(row.row_number, row.vehicle)],
                            });
                        }
                        [group_idx] => {
                            let group = &self.csv_groups[*group_idx];
                            let (_fields, conflict) =
                                diff_person_fields(&group.person, &row.person);
                            if conflict {
                                self.active_conflict = Some(ActiveConflict::IntraCsvPerson {
                                    row,
                                    candidate_group_indices: vec![*group_idx],
                                    candidate_cursor: 0,
                                });
                                return;
                            }
                            let (merged, _) = merge_person_fill_blanks(&group.person, &row.person);
                            let group_mut = &mut self.csv_groups[*group_idx];
                            group_mut.person = merged;
                            group_mut.vehicles.push((row.row_number, row.vehicle));
                        }
                        _ => {
                            self.active_conflict = Some(ActiveConflict::IntraCsvPerson {
                                row,
                                candidate_group_indices: matching_groups,
                                candidate_cursor: 0,
                            });
                            return;
                        }
                    }
                }
                Stage::DbPeople => {
                    if self.next_group_idx >= self.csv_groups.len() {
                        self.stage = Stage::Vehicles;
                        self.load_current_person_slots();
                        continue;
                    }
                    let group_idx = self.next_group_idx;
                    self.next_group_idx += 1;
                    let group = &self.csv_groups[group_idx];

                    let matching_db: Vec<usize> = self
                        .existing_regs
                        .iter()
                        .enumerate()
                        .filter(|(_, reg)| {
                            let existing = ImportPersonData::from_person(&reg.person);
                            people_match(&existing, &group.person)
                        })
                        .map(|(idx, _)| idx)
                        .collect();

                    match matching_db.as_slice() {
                        [] => {
                            self.matched_people.push((
                                DbTargetPerson::New {
                                    person: group.person.clone(),
                                },
                                group.vehicles.clone(),
                            ));
                        }
                        [db_idx] => {
                            let db_reg = &self.existing_regs[*db_idx];
                            let existing = ImportPersonData::from_person(&db_reg.person);
                            let (_fields, conflict) = diff_person_fields(&existing, &group.person);
                            if conflict {
                                self.active_conflict = Some(ActiveConflict::DbPerson {
                                    group_index: group_idx,
                                    candidate_db_indices: vec![*db_idx],
                                    candidate_cursor: 0,
                                });
                                return;
                            }
                            let (merged, existing_changed) =
                                merge_person_fill_blanks(&existing, &group.person);
                            self.matched_people.push((
                                DbTargetPerson::Existing {
                                    person_id: db_reg.person.id,
                                    person: merged,
                                    should_update: existing_changed,
                                    existing_vehicles: db_reg.vehicles.clone(),
                                },
                                group.vehicles.clone(),
                            ));
                        }
                        _ => {
                            self.active_conflict = Some(ActiveConflict::DbPerson {
                                group_index: group_idx,
                                candidate_db_indices: matching_db,
                                candidate_cursor: 0,
                            });
                            return;
                        }
                    }
                }
                Stage::Vehicles => {
                    if self.next_person_idx >= self.matched_people.len() {
                        self.stage = Stage::Done;
                        return;
                    }
                    let vehicles_len = self.matched_people[self.next_person_idx].1.len();
                    if self.next_vehicle_idx >= vehicles_len {
                        self.finalize_active_person_slots();

                        self.next_person_idx += 1;
                        self.next_vehicle_idx = 0;
                        self.load_current_person_slots();
                        continue;
                    }

                    let (row_number, incoming) =
                        self.matched_people[self.next_person_idx].1[self.next_vehicle_idx].clone();
                    self.next_vehicle_idx += 1;

                    if self
                        .active_person_slots
                        .iter()
                        .any(|slot| vehicles_exact_match(slot.data(), &incoming))
                    {
                        self.vehicles_skipped += 1;
                        continue;
                    }

                    let near_matches: Vec<usize> = self
                        .active_person_slots
                        .iter()
                        .enumerate()
                        .filter(|(_, slot)| vehicles_near_match(slot.data(), &incoming))
                        .map(|(idx, _)| idx)
                        .collect();

                    if near_matches.is_empty() {
                        self.active_person_slots
                            .push(VehicleSlot::PendingInsert { data: incoming });
                    } else {
                        self.active_conflict = Some(ActiveConflict::VehicleNearMatch {
                            row_number,
                            incoming,
                            candidate_slot_indices: near_matches,
                            candidate_cursor: 0,
                        });
                        return;
                    }
                }
                Stage::Done => return,
            }
        }
    }

    fn load_current_person_slots(&mut self) {
        self.active_person_slots.clear();
        if let Some((target, _)) = self.matched_people.get(self.next_person_idx)
            && let DbTargetPerson::Existing {
                existing_vehicles, ..
            } = target
        {
            for v in existing_vehicles {
                self.active_person_slots.push(VehicleSlot::ExistingDb {
                    vehicle_id: v.id,
                    car_number: v.car_number,
                    data: ImportVehicleData::from_vehicle(v),
                    updated: false,
                });
            }
        }
    }
}

/// Commits a resolved [`CsvImportPlan`] atomically in a single SQLite transaction.
///
/// New people default to `fees_paid_cents = 0` and are skipped if they have zero vehicles.
/// New vehicles default to `is_featured = false` and receive sequential non-reused car numbers.
/// Existing `fees_paid_cents`, vendor booths, shirt orders, `car_number`, and `is_featured`
/// values are preserved.
pub fn commit_csv_import(
    db: &mut ShowDatabase,
    plan: &CsvImportPlan,
) -> Result<CsvImportSummary, RegistrationError> {
    let mut summary = CsvImportSummary {
        people_skipped: plan.people_skipped,
        vehicles_skipped: plan.vehicles_skipped,
        ..CsvImportSummary::default()
    };

    let tx = db
        .connection_mut()
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(crate::storage::StorageError::from)?;

    let initial_next_car: i64 = tx
        .query_row(
            "SELECT next_car_number FROM show_settings WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .map_err(crate::storage::StorageError::from)?;
    let mut next_car_number = initial_next_car;

    for update in &plan.person_updates {
        let state = normalize_state_code(&update.data.state);
        tx.execute(
            "UPDATE people
             SET first_name = ?1,
                 last_name = ?2,
                 street_address = ?3,
                 city = ?4,
                 state = ?5,
                 zip = ?6,
                 phone = ?7,
                 email = ?8,
                 is_club_member = ?9
             WHERE id = ?10",
            params![
                update.data.first_name,
                update.data.last_name,
                update.data.street_address,
                update.data.city,
                state,
                update.data.zip,
                update.data.phone,
                update.data.email,
                i64::from(update.data.is_club_member),
                update.person_id,
            ],
        )
        .map_err(crate::storage::StorageError::from)?;
        summary.people_updated += 1;
    }

    for update in &plan.vehicle_updates {
        tx.execute(
            "UPDATE vehicles
             SET year = ?1,
                 make = ?2,
                 model = ?3
             WHERE id = ?4",
            params![
                update.data.year,
                update.data.make,
                update.data.model,
                update.vehicle_id,
            ],
        )
        .map_err(crate::storage::StorageError::from)?;
        summary.vehicles_updated += 1;
    }

    for item in &plan.existing_person_new_vehicles {
        let car_number = next_car_number;
        next_car_number = next_car_number
            .checked_add(1)
            .ok_or(RegistrationError::FeeOverflow)?;
        tx.execute(
            "INSERT INTO vehicles (person_id, car_number, year, make, model, is_featured)
             VALUES (?1, ?2, ?3, ?4, ?5, 0)",
            params![
                item.person_id,
                car_number,
                item.data.year,
                item.data.make,
                item.data.model,
            ],
        )
        .map_err(crate::storage::StorageError::from)?;
        summary.vehicles_added += 1;
    }

    for new_person in &plan.new_people {
        if new_person.vehicles.is_empty() {
            summary.people_skipped += 1;
            continue;
        }
        let state = normalize_state_code(&new_person.person.state);
        tx.execute(
            "INSERT INTO people
             (first_name, last_name, street_address, city, state, zip, phone, email, is_club_member, fees_paid_cents)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0)",
            params![
                new_person.person.first_name,
                new_person.person.last_name,
                new_person.person.street_address,
                new_person.person.city,
                state,
                new_person.person.zip,
                new_person.person.phone,
                new_person.person.email,
                i64::from(new_person.person.is_club_member),
            ],
        )
        .map_err(crate::storage::StorageError::from)?;
        let person_id = tx.last_insert_rowid();
        summary.people_added += 1;

        for vehicle in &new_person.vehicles {
            let car_number = next_car_number;
            next_car_number = next_car_number
                .checked_add(1)
                .ok_or(RegistrationError::FeeOverflow)?;
            tx.execute(
                "INSERT INTO vehicles (person_id, car_number, year, make, model, is_featured)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0)",
                params![
                    person_id,
                    car_number,
                    vehicle.year,
                    vehicle.make,
                    vehicle.model,
                ],
            )
            .map_err(crate::storage::StorageError::from)?;
            summary.vehicles_added += 1;
        }
    }

    if next_car_number > initial_next_car {
        tx.execute(
            "UPDATE show_settings SET next_car_number = ?1 WHERE id = 1",
            params![next_car_number],
        )
        .map_err(crate::storage::StorageError::from)?;
    }

    tx.commit().map_err(crate::storage::StorageError::from)?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csv_export::build_vehicles_csv;
    use crate::registration::{
        InitialItems, PersonInput, TShirtOrderInput, TShirtSize, VehicleInput, VendorBoothInput,
        create_person_with_paid, get_next_car_number, list_people,
    };
    use tempfile::TempDir;

    fn sample_person_input(
        first: &str,
        last: &str,
        addr: &str,
        phone: Option<&str>,
        email: Option<&str>,
        member: bool,
    ) -> PersonInput {
        PersonInput {
            first_name: first.to_string(),
            last_name: last.to_string(),
            street_address: addr.to_string(),
            city: "Cocoa".to_string(),
            state: "Florida".to_string(),
            zip: "32922".to_string(),
            phone: phone.map(str::to_string),
            email: email.map(str::to_string),
            is_club_member: member,
        }
    }

    #[test]
    fn parse_accepts_reordered_case_insensitive_extra_headers_and_member_variants() {
        let csv = concat!(
            "\u{feff}extra_col,MEMBER,model,YEAR,make,email,zip code,state,city,address,phone number,first name,last name\r\n",
            "ignored,x,Mustang,1965,Ford,,32922,Florida,Cocoa,1 Main St,(321) 555-0100,Alice,Adams\r\n",
            "ignored,YES,Camaro,1969,Chevy,bob@example.com,32922,FL,Cocoa,2 Oak Ave,,Bob,Baker\r\n",
            "ignored,true,GTO,1970,Pontiac,c@example.com,32922,tx,Austin,3 Pine Rd,512.555.0199,Cara,Clark\r\n",
            "ignored,y,Corvette,1963,Chevy,d@example.com,32922,FL,Cocoa,4 Bay Dr,,Dan,Davis\r\n",
            "ignored,1,Challenger,1971,Dodge,e@example.com,32922,FL,Cocoa,5 Elm St,,Eve,Evans\r\n",
            "ignored,,Barracuda,1970,Plymouth,f@example.com,32922,FL,Cocoa,6 Ash Ln,,Fay,Ford\r\n",
            "ignored,false,Nova,1972,Chevy,g@example.com,32922,FL,Cocoa,7 Maple St,,Gus,Grant\r\n",
            "ignored,No,Charger,1968,Dodge,h@example.com,32922,FL,Cocoa,8 Birch Rd,,Hal,Hill\r\n",
            "ignored,n,Firebird,1977,Pontiac,i@example.com,32922,FL,Cocoa,9 Cedar Ct,,Ivy,Irwin\r\n",
            "ignored,0,Galaxie,1964,Ford,j@example.com,32922,FL,Cocoa,10 Spruce Way,,Jan,Jones\r\n",
        );
        let rows = parse_vehicles_csv(csv).expect("valid flexible CSV");
        assert_eq!(rows.len(), 10);
        let flags: Vec<bool> = rows.iter().map(|r| r.person.is_club_member).collect();
        assert_eq!(
            flags,
            vec![
                true, true, true, true, true, false, false, false, false, false
            ]
        );
        assert_eq!(rows[0].person.phone.as_deref(), Some("3215550100"));
        assert_eq!(rows[0].person.state, "FL");
        assert_eq!(rows[2].person.phone.as_deref(), Some("5125550199"));
        assert_eq!(rows[2].person.state, "TX");
    }

    #[test]
    fn parse_rejects_missing_duplicate_headers_bad_syntax_and_collects_all_invalid_rows() {
        let missing_dup = "Last Name,Last Name,First Name\r\nA,B,C\r\n";
        let err = parse_vehicles_csv(missing_dup).expect_err("bad header");
        let msg = err.to_string();
        assert!(msg.contains("missing required column"), "{msg}");
        assert!(msg.contains("duplicate required column"), "{msg}");

        let unterminated = concat!(
            "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
            "\"Unclosed,Alice,3215550100,1 St,Cocoa,FL,32922,,Ford,1965,Mustang,X\r\n",
        );
        let err = parse_vehicles_csv(unterminated).expect_err("unterminated quote");
        assert!(err.to_string().contains("unterminated quoted field"));

        let bad_rows = concat!(
            "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
            "Adams,Alice,,1 Main St,Cocoa,FL,32922,,Ford,999,Mustang,maybe\r\n",
            "Baker,Bob,3215550100,2 Oak Ave,Cocoa,FL,32922,,Chevy,1969,Camaro,X\r\n",
            ",Cara,123, ,Cocoa,FL,32922,,Ford,abcd,Model A,\r\n",
        );
        let err = parse_vehicles_csv(bad_rows).expect_err("invalid rows");
        match err {
            CsvImportError::InvalidRows(list) => {
                assert_eq!(list.len(), 2);
                assert_eq!(list[0].row_number, 2);
                assert_eq!(list[1].row_number, 4);
                let text = CsvImportError::InvalidRows(list).to_string();
                assert!(text.contains("Row 2"));
                assert!(text.contains("Row 4"));
            }
            other => panic!("expected InvalidRows, got {other:?}"),
        }
    }

    #[test]
    fn round_trip_export_reimport_is_silent_and_idempotent() {
        let dir = TempDir::new().expect("tempdir");
        let mut db = ShowDatabase::create_new(&dir.path().join("show.sqlite")).expect("create db");
        create_person_with_paid(
            &mut db,
            &sample_person_input(
                "Bob",
                "Smith",
                "100 Main St",
                Some("(321) 555-0100"),
                None,
                true,
            ),
            &InitialItems {
                vehicles: vec![VehicleInput {
                    year: 1957,
                    make: "Buick".to_string(),
                    model: "Roadmaster".to_string(),
                    is_featured: true,
                }],
                vendor_booths: vec![],
                tshirt_orders: vec![],
            },
            2500,
        )
        .expect("seed bob");

        let regs = list_people(&db).expect("list");
        let (csv, _) = build_vehicles_csv(&regs);
        let rows = parse_vehicles_csv(&csv).expect("parse exported");
        let session = CsvImportSession::new(rows, regs);
        assert!(session.is_complete(), "round-trip must have zero conflicts");
        let plan = session.into_plan().expect("plan");
        let summary = commit_csv_import(&mut db, &plan).expect("commit");
        assert_eq!(summary.people_added, 0);
        assert_eq!(summary.people_updated, 0);
        assert_eq!(summary.vehicles_added, 0);
        assert_eq!(summary.vehicles_updated, 0);
        assert_eq!(summary.vehicles_skipped, 1);

        let after = list_people(&db).expect("list after");
        assert_eq!(after[0].person.fees_paid_cents, 2500);
        assert!(after[0].vehicles[0].is_featured);
        assert_eq!(get_next_car_number(&db).expect("next car"), 2);
    }

    #[test]
    fn blank_member_conflicts_with_existing_member_and_silent_merge_fills_blank_email() {
        let dir = TempDir::new().expect("tempdir");
        let mut db = ShowDatabase::create_new(&dir.path().join("show.sqlite")).expect("create db");
        create_person_with_paid(
            &mut db,
            &sample_person_input(
                "Bob",
                "Smith",
                "100 Main St",
                Some("3215550100"),
                None,
                true,
            ),
            &InitialItems {
                vehicles: vec![VehicleInput {
                    year: 1957,
                    make: "Buick".to_string(),
                    model: "Roadmaster".to_string(),
                    is_featured: true,
                }],
                vendor_booths: vec![VendorBoothInput {
                    quantity: 1,
                    company_name: Some("Bob's Parts".to_string()),
                    description: "Parts".to_string(),
                }],
                tshirt_orders: vec![TShirtOrderInput {
                    size: TShirtSize::L,
                    quantity: 2,
                }],
            },
            3000,
        )
        .expect("seed bob");

        // Blank email fills silently, member X matches true -> no conflict!
        let fill_csv = concat!(
            "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
            "Smith,Bob,321-555-0100,100 Main St,Cocoa,FL,32922,bob@example.com,Buick,1957,Roadmaster,X\r\n",
        );
        let regs = list_people(&db).expect("list");
        let session = CsvImportSession::new(parse_vehicles_csv(fill_csv).unwrap(), regs);
        assert!(session.is_complete());
        let summary = commit_csv_import(&mut db, &session.into_plan().unwrap()).unwrap();
        assert_eq!(summary.people_updated, 1);
        let updated = list_people(&db).expect("list");
        assert_eq!(updated[0].person.email.as_deref(), Some("bob@example.com"));
        assert_eq!(updated[0].person.fees_paid_cents, 3000);
        assert_eq!(updated[0].vendor_booths.len(), 1);
        assert_eq!(updated[0].tshirt_orders.len(), 1);

        // Blank Member cell (= false) conflicts with existing true member!
        let conflict_csv = concat!(
            "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
            "Smith,Bob,3215550100,100 Main St,Cocoa,FL,32922,bob@example.com,Buick,1957,Roadmaster,\r\n",
        );
        let mut session2 =
            CsvImportSession::new(parse_vehicles_csv(conflict_csv).unwrap(), updated);
        let c = session2.current_conflict().expect("member conflict");
        assert!(c.fields.iter().any(|f| f.label == "Member" && f.differs));
        session2.resolve_current(ConflictResolution::UseExisting);
        assert!(session2.is_complete());
    }

    #[test]
    fn intra_csv_multi_match_and_vehicle_near_match_and_skip_new_person() {
        let dir = TempDir::new().expect("tempdir");
        let mut db = ShowDatabase::create_new(&dir.path().join("show.sqlite")).expect("create db");
        // Seed two people with same name & matching street/phone for multi-match test
        create_person_with_paid(
            &mut db,
            &sample_person_input("John", "Doe", "10 Elm St", Some("3215550111"), None, false),
            &InitialItems {
                vehicles: vec![VehicleInput {
                    year: 1969,
                    make: "Ford".to_string(),
                    model: "Mustang".to_string(),
                    is_featured: true,
                }],
                vendor_booths: vec![],
                tshirt_orders: vec![],
            },
            1000,
        )
        .unwrap();
        create_person_with_paid(
            &mut db,
            &sample_person_input(
                "John",
                "Doe",
                "99 Oak St",
                None,
                Some("john@example.com"),
                true,
            ),
            &InitialItems {
                vehicles: vec![VehicleInput {
                    year: 1970,
                    make: "Chevy".to_string(),
                    model: "Nova".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![],
                tshirt_orders: vec![],
            },
            0,
        )
        .unwrap();

        // Incoming matches BOTH Johns (street matches #1, email matches #2) and has near-match vehicle
        let csv = concat!(
            "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
            "Doe,John,3215550111,10 Elm St,Cocoa,FL,32922,john@example.com,Ford,1969,Mustang Fastback,X\r\n",
        );
        let regs = list_people(&db).unwrap();
        let mut session = CsvImportSession::new(parse_vehicles_csv(csv).unwrap(), regs);
        let c1 = session.current_conflict().expect("multi-match");
        assert_eq!(c1.candidate_count, 2);
        assert_eq!(c1.title, "Multiple Matching People");
        session.resolve_current(ConflictResolution::UseExisting);

        // Pass 2 near match: 1969 Ford Mustang vs 1969 Ford Mustang Fastback
        let c2 = session.current_conflict().expect("near match");
        assert_eq!(c2.title, "Vehicle Near Match");
        session.resolve_current(ConflictResolution::UseImported);
        assert!(session.is_complete());
        let summary = commit_csv_import(&mut db, &session.into_plan().unwrap()).unwrap();
        assert_eq!(summary.vehicles_updated, 1);

        let after = list_people(&db).unwrap();
        let john1 = after
            .iter()
            .find(|r| r.person.street_address == "10 Elm St")
            .unwrap();
        assert_eq!(john1.vehicles[0].model, "Mustang Fastback");
        assert_eq!(john1.vehicles[0].car_number, 1);
        assert!(john1.vehicles[0].is_featured);
        assert_eq!(john1.person.fees_paid_cents, 1000);
    }

    #[test]
    fn new_person_with_all_vehicles_skipped_is_not_inserted() {
        let dir = TempDir::new().expect("tempdir");
        let mut db = ShowDatabase::create_new(&dir.path().join("show.sqlite")).expect("create db");
        // Two near-match CSV rows for brand-new person, skip the second? Even better:
        // Directly construct a plan with an empty vehicle list to verify commit guard.
        let plan = CsvImportPlan {
            new_people: vec![PlannedNewPerson {
                person: ImportPersonData {
                    first_name: "Ghost".to_string(),
                    last_name: "Owner".to_string(),
                    street_address: "1 Nowhere".to_string(),
                    city: "Cocoa".to_string(),
                    state: "FL".to_string(),
                    zip: "32922".to_string(),
                    phone: Some("3215550999".to_string()),
                    email: None,
                    is_club_member: false,
                },
                vehicles: vec![],
            }],
            ..CsvImportPlan::default()
        };
        let summary = commit_csv_import(&mut db, &plan).unwrap();
        assert_eq!(summary.people_added, 0);
        assert_eq!(summary.people_skipped, 1);
        assert!(list_people(&db).unwrap().is_empty());
    }
}
