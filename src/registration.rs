use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::date_util::CalendarDate;
use crate::people_table::cmp_text_ci;
use crate::storage::{ShowDatabase, StorageError};

/// Supported t-shirt sizes in canonical order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TShirtSize {
    S,
    M,
    L,
    XL,
    XXL,
    XXXL,
}

impl TShirtSize {
    /// All valid t-shirt sizes in order from smallest to largest.
    pub const ALL: [Self; 6] = [Self::S, Self::M, Self::L, Self::XL, Self::XXL, Self::XXXL];

    /// Returns the canonical database string for this size.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::S => "S",
            Self::M => "M",
            Self::L => "L",
            Self::XL => "XL",
            Self::XXL => "XXL",
            Self::XXXL => "XXXL",
        }
    }
}

impl fmt::Display for TShirtSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TShirtSize {
    type Err = RegistrationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "S" => Ok(Self::S),
            "M" => Ok(Self::M),
            "L" => Ok(Self::L),
            "XL" => Ok(Self::XL),
            "XXL" => Ok(Self::XXL),
            "XXXL" => Ok(Self::XXXL),
            other => Err(RegistrationError::InvalidTShirtSize(other.to_string())),
        }
    }
}

/// Errors returned by `registration-core` operations.
#[derive(Debug)]
pub enum RegistrationError {
    Storage(StorageError),
    EmptyRequiredField(&'static str),
    InvalidPhone(String),
    InvalidDate(&'static str, String),
    IncompleteDateRange,
    EndDateBeforeStartDate { start: String, end: String },
    MissingContactInfo,
    InvalidYear(i64),
    InvalidQuantity(i64),
    NegativeAmount(&'static str, i64),
    NoItemsForPerson,
    PersonNotFound(i64),
    VehicleNotFound(i64),
    VendorBoothNotFound(i64),
    TShirtOrderNotFound(i64, TShirtSize),
    DuplicateTShirtSize(i64, TShirtSize),
    InvalidTShirtSize(String),
    FeeOverflow,
}

impl fmt::Display for RegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Storage(err) => write!(f, "{err}"),
            Self::EmptyRequiredField(field) => {
                write!(f, "Required field '{field}' cannot be empty.")
            }
            Self::InvalidPhone(value) => {
                write!(
                    f,
                    "Phone number '{value}' must contain exactly 10 ASCII digits."
                )
            }
            Self::InvalidDate(field, value) => {
                write!(
                    f,
                    "Date '{field}' ('{value}') must be a valid date in YYYY-MM-DD format."
                )
            }
            Self::IncompleteDateRange => {
                write!(
                    f,
                    "Both start date and end date must be specified together."
                )
            }
            Self::EndDateBeforeStartDate { start, end } => {
                write!(
                    f,
                    "End date ({end}) must be on or after start date ({start})."
                )
            }
            Self::MissingContactInfo => {
                write!(f, "At least one of phone or email must be provided.")
            }
            Self::InvalidYear(year) => {
                write!(f, "Vehicle year {year} must be between 1000 and 9999.")
            }
            Self::InvalidQuantity(qty) => {
                write!(f, "Quantity {qty} must be at least 1.")
            }
            Self::NegativeAmount(field, cents) => {
                write!(f, "Amount '{field}' ({cents} cents) cannot be negative.")
            }
            Self::NoItemsForPerson => {
                write!(f, "A person must have at least one registered item.")
            }
            Self::PersonNotFound(id) => write!(f, "Person {id} was not found."),
            Self::VehicleNotFound(id) => write!(f, "Vehicle {id} was not found."),
            Self::VendorBoothNotFound(id) => write!(f, "Vendor booth {id} was not found."),
            Self::TShirtOrderNotFound(person_id, size) => {
                write!(f, "Shirt order ({person_id}, {size}) was not found.")
            }
            Self::DuplicateTShirtSize(person_id, size) => {
                write!(
                    f,
                    "Person {person_id} already has a shirt order line for size {size}."
                )
            }
            Self::InvalidTShirtSize(value) => {
                write!(f, "Invalid shirt size '{value}'.")
            }
            Self::FeeOverflow => write!(f, "Fee calculation overflowed i64 cents."),
        }
    }
}

impl std::error::Error for RegistrationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Storage(err) => Some(err),
            _ => None,
        }
    }
}

impl From<StorageError> for RegistrationError {
    fn from(value: StorageError) -> Self {
        Self::Storage(value)
    }
}

impl From<rusqlite::Error> for RegistrationError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Storage(StorageError::Sqlite(value))
    }
}

/// Optional show metadata stored on `show_settings`.
///
/// Dates use canonical ISO-8601 `YYYY-MM-DD` strings. When either date is present,
/// both must be present and `end_date >= start_date`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShowInfo {
    pub show_name: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// Complete per-show configuration: metadata and unit prices.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShowConfig {
    pub info: ShowInfo,
    pub prices: ShowPrices,
}

/// Per-show unit prices in cents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowPrices {
    pub member_vehicle_fee_cents: i64,
    pub non_member_vehicle_fee_cents: i64,
    pub booth_space_fee_cents: i64,
    pub tshirt_prices: BTreeMap<TShirtSize, i64>,
}

impl Default for ShowPrices {
    fn default() -> Self {
        let mut tshirt_prices = BTreeMap::new();
        for size in TShirtSize::ALL {
            tshirt_prices.insert(size, 0);
        }
        Self {
            member_vehicle_fee_cents: 0,
            non_member_vehicle_fee_cents: 0,
            booth_space_fee_cents: 0,
            tshirt_prices,
        }
    }
}

/// Input fields for creating or updating a person record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonInput {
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

/// Persisted person record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub street_address: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub is_club_member: bool,
    pub fees_paid_cents: i64,
}

/// Input fields for registering or updating a vehicle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehicleInput {
    pub year: i64,
    pub make: String,
    pub model: String,
    pub is_featured: bool,
}

/// Persisted vehicle record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vehicle {
    pub id: i64,
    pub person_id: i64,
    pub car_number: i64,
    pub year: i64,
    pub make: String,
    pub model: String,
    pub is_featured: bool,
}

/// Input fields for purchasing or updating a vendor booth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VendorBoothInput {
    pub quantity: i64,
    pub company_name: Option<String>,
    pub description: String,
}

/// Persisted vendor booth record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VendorBooth {
    pub id: i64,
    pub person_id: i64,
    pub quantity: i64,
    pub company_name: Option<String>,
    pub description: String,
}

/// Input fields for adding or updating a t-shirt order line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TShirtOrderInput {
    pub size: TShirtSize,
    pub quantity: i64,
}

/// Persisted t-shirt order line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TShirtOrder {
    pub person_id: i64,
    pub size: TShirtSize,
    pub quantity: i64,
}

/// Initial items submitted when creating a new person.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InitialItems {
    pub vehicles: Vec<VehicleInput>,
    pub vendor_booths: Vec<VendorBoothInput>,
    pub tshirt_orders: Vec<TShirtOrderInput>,
}

/// Vehicle entry submitted when synchronizing an existing person's registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehicleSyncInput {
    pub id: Option<i64>,
    pub input: VehicleInput,
}

/// Vendor booth entry submitted when synchronizing an existing person's registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VendorBoothSyncInput {
    pub id: Option<i64>,
    pub input: VendorBoothInput,
}

/// Full registration snapshot for one person, including dynamically calculated fees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonRegistration {
    pub person: Person,
    pub vehicles: Vec<Vehicle>,
    pub vendor_booths: Vec<VendorBooth>,
    pub tshirt_orders: Vec<TShirtOrder>,
    pub fees_due_cents: i64,
    pub refund_due_cents: i64,
}

/// Outcome of removing one item from a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveOutcome {
    ItemRemoved,
    ItemAndPersonRemoved,
}

struct NormalizedPerson {
    first_name: String,
    last_name: String,
    street_address: String,
    city: String,
    state: String,
    zip: String,
    phone: Option<String>,
    email: Option<String>,
    is_club_member: bool,
}

struct NormalizedVehicle {
    year: i64,
    make: String,
    model: String,
    is_featured: bool,
}

struct NormalizedVendorBooth {
    quantity: i64,
    company_name: Option<String>,
    description: String,
}

/// Trims leading/trailing whitespace and rejects empty strings.
pub fn normalize_required_text(
    field: &'static str,
    raw: &str,
) -> Result<String, RegistrationError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(RegistrationError::EmptyRequiredField(field));
    }
    Ok(trimmed.to_string())
}

/// Trims leading/trailing whitespace and returns `None` when empty.
pub fn normalize_optional_text(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Accepts ASCII digits plus spaces, dashes, dots, and parentheses, validates
/// exactly 10 ASCII digits, and returns the standardized 10-digit string.
pub fn normalize_phone(raw: &str) -> Result<String, RegistrationError> {
    let trimmed = raw.trim();
    let mut digits = String::with_capacity(10);
    for ch in trimmed.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else if matches!(ch, ' ' | '-' | '.' | '(' | ')') {
            continue;
        } else {
            return Err(RegistrationError::InvalidPhone(raw.to_string()));
        }
    }
    if digits.len() != 10 {
        return Err(RegistrationError::InvalidPhone(raw.to_string()));
    }
    Ok(digits)
}

/// Trims and validates an optional phone number.
///
/// Returns `Ok(None)` when `raw` is `None` or whitespace-only; otherwise validates
/// exactly 10 ASCII digits and returns the standardized 10-digit string.
pub fn normalize_optional_phone(raw: Option<&str>) -> Result<Option<String>, RegistrationError> {
    let Some(text) = raw else {
        return Ok(None);
    };
    if text.trim().is_empty() {
        return Ok(None);
    }
    normalize_phone(text).map(Some)
}

/// Trims and validates optional show metadata (name and paired ISO-8601 dates).
pub fn normalize_show_info(info: &ShowInfo) -> Result<ShowInfo, RegistrationError> {
    let show_name = normalize_optional_text(info.show_name.as_deref());
    let start_raw = normalize_optional_text(info.start_date.as_deref());
    let end_raw = normalize_optional_text(info.end_date.as_deref());

    let (start_date, end_date) = match (start_raw, end_raw) {
        (None, None) => (None, None),
        (Some(_), None) | (None, Some(_)) => return Err(RegistrationError::IncompleteDateRange),
        (Some(s), Some(e)) => {
            let start = CalendarDate::parse_iso(&s)
                .ok_or_else(|| RegistrationError::InvalidDate("start_date", s.clone()))?;
            let end = CalendarDate::parse_iso(&e)
                .ok_or_else(|| RegistrationError::InvalidDate("end_date", e.clone()))?;
            let start_iso = start.format_iso();
            let end_iso = end.format_iso();
            if end < start {
                return Err(RegistrationError::EndDateBeforeStartDate {
                    start: start_iso,
                    end: end_iso,
                });
            }
            (Some(start_iso), Some(end_iso))
        }
    };

    Ok(ShowInfo {
        show_name,
        start_date,
        end_date,
    })
}

fn validate_year(year: i64) -> Result<i64, RegistrationError> {
    if !(1000..=9999).contains(&year) {
        return Err(RegistrationError::InvalidYear(year));
    }
    Ok(year)
}

fn validate_quantity(quantity: i64) -> Result<i64, RegistrationError> {
    if quantity < 1 {
        return Err(RegistrationError::InvalidQuantity(quantity));
    }
    Ok(quantity)
}

fn validate_non_negative_cents(field: &'static str, cents: i64) -> Result<i64, RegistrationError> {
    if cents < 0 {
        return Err(RegistrationError::NegativeAmount(field, cents));
    }
    Ok(cents)
}

fn normalize_person(input: &PersonInput) -> Result<NormalizedPerson, RegistrationError> {
    let phone = normalize_optional_phone(input.phone.as_deref())?;
    let email = normalize_optional_text(input.email.as_deref());
    if phone.is_none() && email.is_none() {
        return Err(RegistrationError::MissingContactInfo);
    }
    Ok(NormalizedPerson {
        first_name: normalize_required_text("first_name", &input.first_name)?,
        last_name: normalize_required_text("last_name", &input.last_name)?,
        street_address: normalize_required_text("street_address", &input.street_address)?,
        city: normalize_required_text("city", &input.city)?,
        state: normalize_required_text("state", &input.state)?,
        zip: normalize_required_text("zip", &input.zip)?,
        phone,
        email,
        is_club_member: input.is_club_member,
    })
}

fn normalize_vehicle(input: &VehicleInput) -> Result<NormalizedVehicle, RegistrationError> {
    Ok(NormalizedVehicle {
        year: validate_year(input.year)?,
        make: normalize_required_text("make", &input.make)?,
        model: normalize_required_text("model", &input.model)?,
        is_featured: input.is_featured,
    })
}

fn normalize_booth(input: &VendorBoothInput) -> Result<NormalizedVendorBooth, RegistrationError> {
    Ok(NormalizedVendorBooth {
        quantity: validate_quantity(input.quantity)?,
        company_name: normalize_optional_text(input.company_name.as_deref()),
        description: normalize_required_text("description", &input.description)?,
    })
}

fn ensure_person_exists(conn: &Connection, person_id: i64) -> Result<(), RegistrationError> {
    let exists: Option<i64> = conn
        .query_row("SELECT id FROM people WHERE id = ?1;", [person_id], |row| {
            row.get(0)
        })
        .optional()?;
    if exists.is_none() {
        return Err(RegistrationError::PersonNotFound(person_id));
    }
    Ok(())
}

fn allocate_car_number(tx: &Transaction<'_>) -> Result<i64, RegistrationError> {
    let car_number: i64 = tx.query_row(
        "SELECT next_car_number FROM show_settings WHERE id = 1;",
        [],
        |row| row.get(0),
    )?;
    let next = car_number
        .checked_add(1)
        .ok_or(RegistrationError::FeeOverflow)?;
    tx.execute(
        "UPDATE show_settings SET next_car_number = ?1 WHERE id = 1;",
        [next],
    )?;
    Ok(car_number)
}

fn cleanup_person_if_empty(
    tx: &Transaction<'_>,
    person_id: i64,
) -> Result<RemoveOutcome, RegistrationError> {
    let remaining: i64 = tx.query_row(
        "SELECT
            (SELECT count(*) FROM vehicles WHERE person_id = ?1)
            + (SELECT count(*) FROM vendor_booths WHERE person_id = ?1)
            + (SELECT count(*) FROM tshirt_orders WHERE person_id = ?1);",
        [person_id],
        |row| row.get(0),
    )?;
    if remaining == 0 {
        tx.execute("DELETE FROM people WHERE id = ?1;", [person_id])?;
        Ok(RemoveOutcome::ItemAndPersonRemoved)
    } else {
        Ok(RemoveOutcome::ItemRemoved)
    }
}

fn read_show_info_conn(conn: &Connection) -> Result<ShowInfo, RegistrationError> {
    let (show_name, start_date, end_date) = conn.query_row(
        "SELECT show_name, start_date, end_date FROM show_settings WHERE id = 1;",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    Ok(ShowInfo {
        show_name,
        start_date,
        end_date,
    })
}

fn read_show_prices_conn(conn: &Connection) -> Result<ShowPrices, RegistrationError> {
    let (member_vehicle_fee_cents, non_member_vehicle_fee_cents, booth_space_fee_cents) = conn
        .query_row(
            "SELECT member_vehicle_fee_cents, non_member_vehicle_fee_cents, booth_space_fee_cents
             FROM show_settings WHERE id = 1;",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;

    let mut stmt = conn.prepare("SELECT size, unit_price_cents FROM tshirt_prices;")?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;
    let mut tshirt_prices = BTreeMap::new();
    for row in rows {
        let (size_str, cents) = row?;
        let size = TShirtSize::from_str(&size_str)?;
        tshirt_prices.insert(size, cents);
    }

    Ok(ShowPrices {
        member_vehicle_fee_cents,
        non_member_vehicle_fee_cents,
        booth_space_fee_cents,
        tshirt_prices,
    })
}

fn read_person_conn(conn: &Connection, person_id: i64) -> Result<Person, RegistrationError> {
    let person = conn
        .query_row(
            "SELECT id, first_name, last_name, street_address, city, state, zip, phone, email,
                    is_club_member, fees_paid_cents
             FROM people WHERE id = ?1;",
            [person_id],
            |row| {
                let member_int: i64 = row.get(9)?;
                Ok(Person {
                    id: row.get(0)?,
                    first_name: row.get(1)?,
                    last_name: row.get(2)?,
                    street_address: row.get(3)?,
                    city: row.get(4)?,
                    state: row.get(5)?,
                    zip: row.get(6)?,
                    phone: row.get(7)?,
                    email: row.get(8)?,
                    is_club_member: member_int != 0,
                    fees_paid_cents: row.get(10)?,
                })
            },
        )
        .optional()?;
    person.ok_or(RegistrationError::PersonNotFound(person_id))
}

fn read_vehicles_conn(
    conn: &Connection,
    person_id: i64,
) -> Result<Vec<Vehicle>, RegistrationError> {
    let mut stmt = conn.prepare(
        "SELECT id, person_id, car_number, year, make, model, is_featured
         FROM vehicles WHERE person_id = ?1 ORDER BY car_number;",
    )?;
    let rows = stmt.query_map([person_id], |row| {
        let featured_int: i64 = row.get(6)?;
        Ok(Vehicle {
            id: row.get(0)?,
            person_id: row.get(1)?,
            car_number: row.get(2)?,
            year: row.get(3)?,
            make: row.get(4)?,
            model: row.get(5)?,
            is_featured: featured_int != 0,
        })
    })?;
    let mut vehicles = Vec::new();
    for row in rows {
        vehicles.push(row?);
    }
    Ok(vehicles)
}

fn read_booths_conn(
    conn: &Connection,
    person_id: i64,
) -> Result<Vec<VendorBooth>, RegistrationError> {
    let mut stmt = conn.prepare(
        "SELECT id, person_id, quantity, company_name, description
         FROM vendor_booths WHERE person_id = ?1 ORDER BY id;",
    )?;
    let rows = stmt.query_map([person_id], |row| {
        Ok(VendorBooth {
            id: row.get(0)?,
            person_id: row.get(1)?,
            quantity: row.get(2)?,
            company_name: row.get(3)?,
            description: row.get(4)?,
        })
    })?;
    let mut booths = Vec::new();
    for row in rows {
        booths.push(row?);
    }
    Ok(booths)
}

fn read_shirts_conn(
    conn: &Connection,
    person_id: i64,
) -> Result<Vec<TShirtOrder>, RegistrationError> {
    let mut stmt = conn.prepare(
        "SELECT person_id, size, quantity
         FROM tshirt_orders WHERE person_id = ?1;",
    )?;
    let rows = stmt.query_map([person_id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)?,
        ))
    })?;
    let mut shirts = Vec::new();
    for row in rows {
        let (pid, size_str, quantity) = row?;
        shirts.push(TShirtOrder {
            person_id: pid,
            size: TShirtSize::from_str(&size_str)?,
            quantity,
        });
    }
    shirts.sort_by_key(|order| order.size);
    Ok(shirts)
}

fn compute_fees_due_cents(
    is_club_member: bool,
    vehicle_count: usize,
    vendor_booths: &[VendorBooth],
    tshirt_orders: &[TShirtOrder],
    prices: &ShowPrices,
) -> Result<i64, RegistrationError> {
    let vehicle_unit_fee = if is_club_member {
        prices.member_vehicle_fee_cents
    } else {
        prices.non_member_vehicle_fee_cents
    };
    let vehicle_count_i64 =
        i64::try_from(vehicle_count).map_err(|_| RegistrationError::FeeOverflow)?;
    let vehicle_total = vehicle_count_i64
        .checked_mul(vehicle_unit_fee)
        .ok_or(RegistrationError::FeeOverflow)?;

    let mut booth_qty_total: i64 = 0;
    for booth in vendor_booths {
        booth_qty_total = booth_qty_total
            .checked_add(booth.quantity)
            .ok_or(RegistrationError::FeeOverflow)?;
    }
    let booth_total = booth_qty_total
        .checked_mul(prices.booth_space_fee_cents)
        .ok_or(RegistrationError::FeeOverflow)?;

    let mut shirt_total: i64 = 0;
    for order in tshirt_orders {
        let unit_price = prices.tshirt_prices.get(&order.size).copied().unwrap_or(0);
        let line_total = order
            .quantity
            .checked_mul(unit_price)
            .ok_or(RegistrationError::FeeOverflow)?;
        shirt_total = shirt_total
            .checked_add(line_total)
            .ok_or(RegistrationError::FeeOverflow)?;
    }

    vehicle_total
        .checked_add(booth_total)
        .and_then(|sum| sum.checked_add(shirt_total))
        .ok_or(RegistrationError::FeeOverflow)
}

/// Computes refund due from fees paid and fees due (`0` when not overpaid).
pub fn compute_refund_due_cents(fees_paid_cents: i64, fees_due_cents: i64) -> i64 {
    if fees_paid_cents > fees_due_cents {
        fees_paid_cents - fees_due_cents
    } else {
        0
    }
}

/// Reads the current show metadata (name and dates).
pub fn get_show_info(db: &ShowDatabase) -> Result<ShowInfo, RegistrationError> {
    read_show_info_conn(db.connection())
}

/// Validates and updates the show metadata (name and dates) atomically.
pub fn update_show_info(db: &mut ShowDatabase, info: &ShowInfo) -> Result<(), RegistrationError> {
    let normalized = normalize_show_info(info)?;
    db.connection().execute(
        "UPDATE show_settings
         SET show_name = ?1,
             start_date = ?2,
             end_date = ?3
         WHERE id = 1;",
        params![
            normalized.show_name,
            normalized.start_date,
            normalized.end_date
        ],
    )?;
    Ok(())
}

/// Reads the complete per-show configuration (metadata and unit prices).
pub fn get_show_config(db: &ShowDatabase) -> Result<ShowConfig, RegistrationError> {
    Ok(ShowConfig {
        info: read_show_info_conn(db.connection())?,
        prices: read_show_prices_conn(db.connection())?,
    })
}

/// Validates and updates the complete per-show configuration atomically.
pub fn update_show_config(
    db: &mut ShowDatabase,
    config: &ShowConfig,
) -> Result<(), RegistrationError> {
    let info = normalize_show_info(&config.info)?;
    let member_fee = validate_non_negative_cents(
        "member_vehicle_fee_cents",
        config.prices.member_vehicle_fee_cents,
    )?;
    let non_member_fee = validate_non_negative_cents(
        "non_member_vehicle_fee_cents",
        config.prices.non_member_vehicle_fee_cents,
    )?;
    let booth_fee =
        validate_non_negative_cents("booth_space_fee_cents", config.prices.booth_space_fee_cents)?;
    for (&size, &cents) in &config.prices.tshirt_prices {
        validate_non_negative_cents(size.as_str(), cents)?;
    }

    let tx = db.connection_mut().transaction()?;
    tx.execute(
        "UPDATE show_settings
         SET show_name = ?1,
             start_date = ?2,
             end_date = ?3,
             member_vehicle_fee_cents = ?4,
             non_member_vehicle_fee_cents = ?5,
             booth_space_fee_cents = ?6
         WHERE id = 1;",
        params![
            info.show_name,
            info.start_date,
            info.end_date,
            member_fee,
            non_member_fee,
            booth_fee
        ],
    )?;
    for (&size, &cents) in &config.prices.tshirt_prices {
        tx.execute(
            "UPDATE tshirt_prices SET unit_price_cents = ?1 WHERE size = ?2;",
            params![cents, size.as_str()],
        )?;
    }
    validate_all_people_fees_conn(&tx)?;
    tx.commit()?;
    Ok(())
}

/// Reads the current per-show unit prices.
pub fn get_show_prices(db: &ShowDatabase) -> Result<ShowPrices, RegistrationError> {
    read_show_prices_conn(db.connection())
}

/// Reads the next sequential car registration number to assign.
pub fn get_next_car_number(db: &ShowDatabase) -> Result<i64, RegistrationError> {
    let next: i64 = db.connection().query_row(
        "SELECT next_car_number FROM show_settings WHERE id = 1;",
        [],
        |row| row.get(0),
    )?;
    Ok(next)
}

fn read_person_registration_conn(
    conn: &Connection,
    person_id: i64,
) -> Result<PersonRegistration, RegistrationError> {
    let person = read_person_conn(conn, person_id)?;
    let vehicles = read_vehicles_conn(conn, person_id)?;
    let vendor_booths = read_booths_conn(conn, person_id)?;
    let tshirt_orders = read_shirts_conn(conn, person_id)?;
    let prices = read_show_prices_conn(conn)?;
    let fees_due_cents = compute_fees_due_cents(
        person.is_club_member,
        vehicles.len(),
        &vendor_booths,
        &tshirt_orders,
        &prices,
    )?;
    let refund_due_cents = compute_refund_due_cents(person.fees_paid_cents, fees_due_cents);

    Ok(PersonRegistration {
        person,
        vehicles,
        vendor_booths,
        tshirt_orders,
        fees_due_cents,
        refund_due_cents,
    })
}

fn validate_all_people_fees_conn(conn: &Connection) -> Result<(), RegistrationError> {
    let mut stmt = conn.prepare("SELECT id FROM people;")?;
    let ids: Vec<i64> = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    for id in ids {
        read_person_registration_conn(conn, id)?;
    }
    Ok(())
}

/// Validates and updates per-show unit prices atomically.
pub fn update_show_prices(
    db: &mut ShowDatabase,
    prices: &ShowPrices,
) -> Result<(), RegistrationError> {
    let member_fee =
        validate_non_negative_cents("member_vehicle_fee_cents", prices.member_vehicle_fee_cents)?;
    let non_member_fee = validate_non_negative_cents(
        "non_member_vehicle_fee_cents",
        prices.non_member_vehicle_fee_cents,
    )?;
    let booth_fee =
        validate_non_negative_cents("booth_space_fee_cents", prices.booth_space_fee_cents)?;
    for (&size, &cents) in &prices.tshirt_prices {
        validate_non_negative_cents(size.as_str(), cents)?;
    }

    let tx = db.connection_mut().transaction()?;
    tx.execute(
        "UPDATE show_settings
         SET member_vehicle_fee_cents = ?1,
             non_member_vehicle_fee_cents = ?2,
             booth_space_fee_cents = ?3
         WHERE id = 1;",
        params![member_fee, non_member_fee, booth_fee],
    )?;
    for (&size, &cents) in &prices.tshirt_prices {
        tx.execute(
            "UPDATE tshirt_prices SET unit_price_cents = ?1 WHERE size = ?2;",
            params![cents, size.as_str()],
        )?;
    }
    validate_all_people_fees_conn(&tx)?;
    tx.commit()?;
    Ok(())
}

/// Creates a new person and at least one item in a single transaction with `fees_paid_cents = 0`.
pub fn create_person(
    db: &mut ShowDatabase,
    input: &PersonInput,
    items: &InitialItems,
) -> Result<PersonRegistration, RegistrationError> {
    create_person_with_paid(db, input, items, 0)
}

/// Creates a new person, initial items, and initial `fees_paid_cents` in a single transaction.
pub fn create_person_with_paid(
    db: &mut ShowDatabase,
    input: &PersonInput,
    items: &InitialItems,
    fees_paid_cents: i64,
) -> Result<PersonRegistration, RegistrationError> {
    let paid_cents = validate_non_negative_cents("fees_paid_cents", fees_paid_cents)?;
    let person = normalize_person(input)?;
    if items.vehicles.is_empty() && items.vendor_booths.is_empty() && items.tshirt_orders.is_empty()
    {
        return Err(RegistrationError::NoItemsForPerson);
    }

    let mut vehicles = Vec::with_capacity(items.vehicles.len());
    for vehicle in &items.vehicles {
        vehicles.push(normalize_vehicle(vehicle)?);
    }
    let mut booths = Vec::with_capacity(items.vendor_booths.len());
    for booth in &items.vendor_booths {
        booths.push(normalize_booth(booth)?);
    }
    let mut seen_sizes = BTreeSet::new();
    let mut shirts = Vec::with_capacity(items.tshirt_orders.len());
    for shirt in &items.tshirt_orders {
        let qty = validate_quantity(shirt.quantity)?;
        if !seen_sizes.insert(shirt.size) {
            return Err(RegistrationError::DuplicateTShirtSize(0, shirt.size));
        }
        shirts.push((shirt.size, qty));
    }

    let tx = db.connection_mut().transaction()?;
    tx.execute(
        "INSERT INTO people (
            first_name, last_name, street_address, city, state, zip, phone, email,
            is_club_member, fees_paid_cents
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10);",
        params![
            person.first_name,
            person.last_name,
            person.street_address,
            person.city,
            person.state,
            person.zip,
            person.phone,
            person.email,
            i64::from(person.is_club_member),
            paid_cents,
        ],
    )?;
    let person_id = tx.last_insert_rowid();

    for vehicle in vehicles {
        let car_number = allocate_car_number(&tx)?;
        tx.execute(
            "INSERT INTO vehicles (person_id, car_number, year, make, model, is_featured)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6);",
            params![
                person_id,
                car_number,
                vehicle.year,
                vehicle.make,
                vehicle.model,
                i64::from(vehicle.is_featured),
            ],
        )?;
    }

    for booth in booths {
        tx.execute(
            "INSERT INTO vendor_booths (person_id, quantity, company_name, description)
             VALUES (?1, ?2, ?3, ?4);",
            params![
                person_id,
                booth.quantity,
                booth.company_name,
                booth.description
            ],
        )?;
    }

    for (size, qty) in shirts {
        tx.execute(
            "INSERT INTO tshirt_orders (person_id, size, quantity) VALUES (?1, ?2, ?3);",
            params![person_id, size.as_str(), qty],
        )?;
    }

    let reg = read_person_registration_conn(&tx, person_id)?;
    tx.commit()?;
    Ok(reg)
}

/// Atomically updates a person, `fees_paid_cents`, and all owned items.
///
/// Removes the person and returns `Ok(None)` when no vehicles, booths, or t-shirts remain.
pub fn save_person_registration(
    db: &mut ShowDatabase,
    person_id: i64,
    input: &PersonInput,
    fees_paid_cents: i64,
    vehicles: &[VehicleSyncInput],
    booths: &[VendorBoothSyncInput],
    tshirts: &[TShirtOrderInput],
) -> Result<Option<PersonRegistration>, RegistrationError> {
    let paid_cents = validate_non_negative_cents("fees_paid_cents", fees_paid_cents)?;
    let person = normalize_person(input)?;

    let mut norm_vehicles = Vec::with_capacity(vehicles.len());
    let mut keep_vehicle_ids = BTreeSet::new();
    for entry in vehicles {
        if let Some(id) = entry.id
            && !keep_vehicle_ids.insert(id)
        {
            return Err(RegistrationError::VehicleNotFound(id));
        }
        norm_vehicles.push((entry.id, normalize_vehicle(&entry.input)?));
    }

    let mut norm_booths = Vec::with_capacity(booths.len());
    let mut keep_booth_ids = BTreeSet::new();
    for entry in booths {
        if let Some(id) = entry.id
            && !keep_booth_ids.insert(id)
        {
            return Err(RegistrationError::VendorBoothNotFound(id));
        }
        norm_booths.push((entry.id, normalize_booth(&entry.input)?));
    }

    let mut seen_sizes = BTreeSet::new();
    let mut norm_shirts = Vec::with_capacity(tshirts.len());
    for shirt in tshirts {
        let qty = validate_quantity(shirt.quantity)?;
        if !seen_sizes.insert(shirt.size) {
            return Err(RegistrationError::DuplicateTShirtSize(
                person_id, shirt.size,
            ));
        }
        norm_shirts.push((shirt.size, qty));
    }

    let tx = db.connection_mut().transaction()?;
    ensure_person_exists(&tx, person_id)?;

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
             is_club_member = ?9,
             fees_paid_cents = ?10
         WHERE id = ?11;",
        params![
            person.first_name,
            person.last_name,
            person.street_address,
            person.city,
            person.state,
            person.zip,
            person.phone,
            person.email,
            i64::from(person.is_club_member),
            paid_cents,
            person_id,
        ],
    )?;

    // Reconcile vehicles: delete removed, update kept (preserving car_number), insert new.
    let existing_vehicle_ids: Vec<i64> = {
        let mut stmt = tx.prepare("SELECT id FROM vehicles WHERE person_id = ?1;")?;
        stmt.query_map([person_id], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?
    };
    for id in existing_vehicle_ids {
        if !keep_vehicle_ids.contains(&id) {
            tx.execute(
                "DELETE FROM vehicles WHERE id = ?1 AND person_id = ?2;",
                params![id, person_id],
            )?;
        }
    }
    for (id_opt, vehicle) in norm_vehicles {
        match id_opt {
            Some(id) => {
                let changed = tx.execute(
                    "UPDATE vehicles
                     SET year = ?1, make = ?2, model = ?3, is_featured = ?4
                     WHERE id = ?5 AND person_id = ?6;",
                    params![
                        vehicle.year,
                        vehicle.make,
                        vehicle.model,
                        i64::from(vehicle.is_featured),
                        id,
                        person_id,
                    ],
                )?;
                if changed == 0 {
                    return Err(RegistrationError::VehicleNotFound(id));
                }
            }
            None => {
                let car_number = allocate_car_number(&tx)?;
                tx.execute(
                    "INSERT INTO vehicles (person_id, car_number, year, make, model, is_featured)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6);",
                    params![
                        person_id,
                        car_number,
                        vehicle.year,
                        vehicle.make,
                        vehicle.model,
                        i64::from(vehicle.is_featured),
                    ],
                )?;
            }
        }
    }

    // Reconcile vendor booths: delete removed, update kept, insert new.
    let existing_booth_ids: Vec<i64> = {
        let mut stmt = tx.prepare("SELECT id FROM vendor_booths WHERE person_id = ?1;")?;
        stmt.query_map([person_id], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?
    };
    for id in existing_booth_ids {
        if !keep_booth_ids.contains(&id) {
            tx.execute(
                "DELETE FROM vendor_booths WHERE id = ?1 AND person_id = ?2;",
                params![id, person_id],
            )?;
        }
    }
    for (id_opt, booth) in norm_booths {
        match id_opt {
            Some(id) => {
                let changed = tx.execute(
                    "UPDATE vendor_booths
                     SET quantity = ?1, company_name = ?2, description = ?3
                     WHERE id = ?4 AND person_id = ?5;",
                    params![
                        booth.quantity,
                        booth.company_name,
                        booth.description,
                        id,
                        person_id,
                    ],
                )?;
                if changed == 0 {
                    return Err(RegistrationError::VendorBoothNotFound(id));
                }
            }
            None => {
                tx.execute(
                    "INSERT INTO vendor_booths (person_id, quantity, company_name, description)
                     VALUES (?1, ?2, ?3, ?4);",
                    params![
                        person_id,
                        booth.quantity,
                        booth.company_name,
                        booth.description,
                    ],
                )?;
            }
        }
    }

    // Reconcile t-shirt orders: delete omitted sizes, upsert kept/new sizes.
    let existing_sizes: Vec<String> = {
        let mut stmt = tx.prepare("SELECT size FROM tshirt_orders WHERE person_id = ?1;")?;
        stmt.query_map([person_id], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?
    };
    for size_str in existing_sizes {
        let size = TShirtSize::from_str(&size_str)?;
        if !seen_sizes.contains(&size) {
            tx.execute(
                "DELETE FROM tshirt_orders WHERE person_id = ?1 AND size = ?2;",
                params![person_id, size_str],
            )?;
        }
    }
    for (size, qty) in norm_shirts {
        tx.execute(
            "INSERT INTO tshirt_orders (person_id, size, quantity) VALUES (?1, ?2, ?3)
             ON CONFLICT(person_id, size) DO UPDATE SET quantity = excluded.quantity;",
            params![person_id, size.as_str(), qty],
        )?;
    }

    match cleanup_person_if_empty(&tx, person_id)? {
        RemoveOutcome::ItemAndPersonRemoved => {
            tx.commit()?;
            Ok(None)
        }
        RemoveOutcome::ItemRemoved => {
            let reg = read_person_registration_conn(&tx, person_id)?;
            tx.commit()?;
            Ok(Some(reg))
        }
    }
}

/// Reads a full person registration including dynamically calculated fees due and refund due.
pub fn get_person(
    db: &ShowDatabase,
    person_id: i64,
) -> Result<PersonRegistration, RegistrationError> {
    read_person_registration_conn(db.connection(), person_id)
}

/// Lists all person registrations ordered case-insensitively (Unicode) by last name,
/// first name, and id.
pub fn list_people(db: &ShowDatabase) -> Result<Vec<PersonRegistration>, RegistrationError> {
    let mut stmt = db.connection().prepare("SELECT id FROM people;")?;
    let ids: Vec<i64> = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut people = ids
        .into_iter()
        .map(|id| get_person(db, id))
        .collect::<Result<Vec<_>, _>>()?;
    people.sort_by(|a, b| {
        cmp_text_ci(&a.person.last_name, &b.person.last_name)
            .then_with(|| cmp_text_ci(&a.person.first_name, &b.person.first_name))
            .then_with(|| a.person.id.cmp(&b.person.id))
    });
    Ok(people)
}

/// Updates a person's personal, contact, and membership fields.
pub fn update_person(
    db: &mut ShowDatabase,
    person_id: i64,
    input: &PersonInput,
) -> Result<PersonRegistration, RegistrationError> {
    let person = normalize_person(input)?;
    let tx = db.connection_mut().transaction()?;
    let changed = tx.execute(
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
         WHERE id = ?10;",
        params![
            person.first_name,
            person.last_name,
            person.street_address,
            person.city,
            person.state,
            person.zip,
            person.phone,
            person.email,
            i64::from(person.is_club_member),
            person_id,
        ],
    )?;
    if changed == 0 {
        return Err(RegistrationError::PersonNotFound(person_id));
    }
    let reg = read_person_registration_conn(&tx, person_id)?;
    tx.commit()?;
    Ok(reg)
}

/// Sets a person's total `fees_paid_cents` (overpayment is allowed).
pub fn set_fees_paid(
    db: &mut ShowDatabase,
    person_id: i64,
    fees_paid_cents: i64,
) -> Result<PersonRegistration, RegistrationError> {
    let cents = validate_non_negative_cents("fees_paid_cents", fees_paid_cents)?;
    let tx = db.connection_mut().transaction()?;
    let changed = tx.execute(
        "UPDATE people SET fees_paid_cents = ?1 WHERE id = ?2;",
        params![cents, person_id],
    )?;
    if changed == 0 {
        return Err(RegistrationError::PersonNotFound(person_id));
    }
    let reg = read_person_registration_conn(&tx, person_id)?;
    tx.commit()?;
    Ok(reg)
}

/// Deletes a person record; SQLite cascades deletion to all owned items.
pub fn delete_person(db: &mut ShowDatabase, person_id: i64) -> Result<(), RegistrationError> {
    let changed = db
        .connection()
        .execute("DELETE FROM people WHERE id = ?1;", [person_id])?;
    if changed == 0 {
        return Err(RegistrationError::PersonNotFound(person_id));
    }
    Ok(())
}

/// Calculates a person's current `fees_due_cents` from current show unit prices.
pub fn calculate_fees_due_cents(
    db: &ShowDatabase,
    person_id: i64,
) -> Result<i64, RegistrationError> {
    Ok(get_person(db, person_id)?.fees_due_cents)
}

/// Adds a vehicle to an existing person and assigns the next sequential `car_number`.
pub fn add_vehicle(
    db: &mut ShowDatabase,
    person_id: i64,
    input: &VehicleInput,
) -> Result<Vehicle, RegistrationError> {
    let vehicle = normalize_vehicle(input)?;
    let tx = db.connection_mut().transaction()?;
    ensure_person_exists(&tx, person_id)?;
    let car_number = allocate_car_number(&tx)?;
    tx.execute(
        "INSERT INTO vehicles (person_id, car_number, year, make, model, is_featured)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6);",
        params![
            person_id,
            car_number,
            vehicle.year,
            vehicle.make,
            vehicle.model,
            i64::from(vehicle.is_featured),
        ],
    )?;
    let id = tx.last_insert_rowid();
    read_person_registration_conn(&tx, person_id)?;
    tx.commit()?;
    Ok(Vehicle {
        id,
        person_id,
        car_number,
        year: vehicle.year,
        make: vehicle.make,
        model: vehicle.model,
        is_featured: vehicle.is_featured,
    })
}

/// Updates a vehicle's attributes without changing its `car_number`.
pub fn update_vehicle(
    db: &mut ShowDatabase,
    vehicle_id: i64,
    input: &VehicleInput,
) -> Result<Vehicle, RegistrationError> {
    let vehicle = normalize_vehicle(input)?;
    let changed = db.connection().execute(
        "UPDATE vehicles
         SET year = ?1, make = ?2, model = ?3, is_featured = ?4
         WHERE id = ?5;",
        params![
            vehicle.year,
            vehicle.make,
            vehicle.model,
            i64::from(vehicle.is_featured),
            vehicle_id,
        ],
    )?;
    if changed == 0 {
        return Err(RegistrationError::VehicleNotFound(vehicle_id));
    }
    let updated = db.connection().query_row(
        "SELECT id, person_id, car_number, year, make, model, is_featured
         FROM vehicles WHERE id = ?1;",
        [vehicle_id],
        |row| {
            let featured_int: i64 = row.get(6)?;
            Ok(Vehicle {
                id: row.get(0)?,
                person_id: row.get(1)?,
                car_number: row.get(2)?,
                year: row.get(3)?,
                make: row.get(4)?,
                model: row.get(5)?,
                is_featured: featured_int != 0,
            })
        },
    )?;
    Ok(updated)
}

/// Removes a vehicle and removes its owning person if no items remain.
pub fn remove_vehicle(
    db: &mut ShowDatabase,
    vehicle_id: i64,
) -> Result<RemoveOutcome, RegistrationError> {
    let tx = db.connection_mut().transaction()?;
    let person_id: i64 = tx
        .query_row(
            "SELECT person_id FROM vehicles WHERE id = ?1;",
            [vehicle_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(RegistrationError::VehicleNotFound(vehicle_id))?;
    tx.execute("DELETE FROM vehicles WHERE id = ?1;", [vehicle_id])?;
    let outcome = cleanup_person_if_empty(&tx, person_id)?;
    tx.commit()?;
    Ok(outcome)
}

/// Adds a vendor booth record to an existing person.
pub fn add_vendor_booth(
    db: &mut ShowDatabase,
    person_id: i64,
    input: &VendorBoothInput,
) -> Result<VendorBooth, RegistrationError> {
    let booth = normalize_booth(input)?;
    let tx = db.connection_mut().transaction()?;
    ensure_person_exists(&tx, person_id)?;
    tx.execute(
        "INSERT INTO vendor_booths (person_id, quantity, company_name, description)
         VALUES (?1, ?2, ?3, ?4);",
        params![
            person_id,
            booth.quantity,
            booth.company_name,
            booth.description
        ],
    )?;
    let id = tx.last_insert_rowid();
    read_person_registration_conn(&tx, person_id)?;
    tx.commit()?;
    Ok(VendorBooth {
        id,
        person_id,
        quantity: booth.quantity,
        company_name: booth.company_name,
        description: booth.description,
    })
}

/// Updates an existing vendor booth record.
pub fn update_vendor_booth(
    db: &mut ShowDatabase,
    booth_id: i64,
    input: &VendorBoothInput,
) -> Result<VendorBooth, RegistrationError> {
    let booth = normalize_booth(input)?;
    let tx = db.connection_mut().transaction()?;
    let changed = tx.execute(
        "UPDATE vendor_booths
         SET quantity = ?1, company_name = ?2, description = ?3
         WHERE id = ?4;",
        params![
            booth.quantity,
            booth.company_name,
            booth.description,
            booth_id
        ],
    )?;
    if changed == 0 {
        return Err(RegistrationError::VendorBoothNotFound(booth_id));
    }
    let updated = tx.query_row(
        "SELECT id, person_id, quantity, company_name, description
         FROM vendor_booths WHERE id = ?1;",
        [booth_id],
        |row| {
            Ok(VendorBooth {
                id: row.get(0)?,
                person_id: row.get(1)?,
                quantity: row.get(2)?,
                company_name: row.get(3)?,
                description: row.get(4)?,
            })
        },
    )?;
    read_person_registration_conn(&tx, updated.person_id)?;
    tx.commit()?;
    Ok(updated)
}

/// Removes a vendor booth and removes its owning person if no items remain.
pub fn remove_vendor_booth(
    db: &mut ShowDatabase,
    booth_id: i64,
) -> Result<RemoveOutcome, RegistrationError> {
    let tx = db.connection_mut().transaction()?;
    let person_id: i64 = tx
        .query_row(
            "SELECT person_id FROM vendor_booths WHERE id = ?1;",
            [booth_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(RegistrationError::VendorBoothNotFound(booth_id))?;
    tx.execute("DELETE FROM vendor_booths WHERE id = ?1;", [booth_id])?;
    let outcome = cleanup_person_if_empty(&tx, person_id)?;
    tx.commit()?;
    Ok(outcome)
}

/// Adds a t-shirt order line for a person and size. Fails if that size already exists.
pub fn add_tshirt_order(
    db: &mut ShowDatabase,
    person_id: i64,
    input: &TShirtOrderInput,
) -> Result<TShirtOrder, RegistrationError> {
    let quantity = validate_quantity(input.quantity)?;
    let tx = db.connection_mut().transaction()?;
    ensure_person_exists(&tx, person_id)?;
    let exists: Option<i64> = tx
        .query_row(
            "SELECT 1 FROM tshirt_orders WHERE person_id = ?1 AND size = ?2;",
            params![person_id, input.size.as_str()],
            |row| row.get(0),
        )
        .optional()?;
    if exists.is_some() {
        return Err(RegistrationError::DuplicateTShirtSize(
            person_id, input.size,
        ));
    }
    tx.execute(
        "INSERT INTO tshirt_orders (person_id, size, quantity) VALUES (?1, ?2, ?3);",
        params![person_id, input.size.as_str(), quantity],
    )?;
    read_person_registration_conn(&tx, person_id)?;
    tx.commit()?;
    Ok(TShirtOrder {
        person_id,
        size: input.size,
        quantity,
    })
}

/// Updates the quantity of an existing t-shirt order line.
pub fn update_tshirt_order(
    db: &mut ShowDatabase,
    person_id: i64,
    input: &TShirtOrderInput,
) -> Result<TShirtOrder, RegistrationError> {
    let quantity = validate_quantity(input.quantity)?;
    let tx = db.connection_mut().transaction()?;
    let changed = tx.execute(
        "UPDATE tshirt_orders SET quantity = ?1 WHERE person_id = ?2 AND size = ?3;",
        params![quantity, person_id, input.size.as_str()],
    )?;
    if changed == 0 {
        return Err(RegistrationError::TShirtOrderNotFound(
            person_id, input.size,
        ));
    }
    read_person_registration_conn(&tx, person_id)?;
    tx.commit()?;
    Ok(TShirtOrder {
        person_id,
        size: input.size,
        quantity,
    })
}

/// Removes a t-shirt order line and removes its owning person if no items remain.
pub fn remove_tshirt_order(
    db: &mut ShowDatabase,
    person_id: i64,
    size: TShirtSize,
) -> Result<RemoveOutcome, RegistrationError> {
    let tx = db.connection_mut().transaction()?;
    let changed = tx.execute(
        "DELETE FROM tshirt_orders WHERE person_id = ?1 AND size = ?2;",
        params![person_id, size.as_str()],
    )?;
    if changed == 0 {
        return Err(RegistrationError::TShirtOrderNotFound(person_id, size));
    }
    let outcome = cleanup_person_if_empty(&tx, person_id)?;
    tx.commit()?;
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn sample_person(is_club_member: bool) -> PersonInput {
        PersonInput {
            first_name: "Ada".to_string(),
            last_name: "Lovelace".to_string(),
            street_address: "10 Downing St".to_string(),
            city: "Springfield".to_string(),
            state: "IL".to_string(),
            zip: "62701".to_string(),
            phone: Some("(555) 123-4567".to_string()),
            email: Some("ada@example.com".to_string()),
            is_club_member,
        }
    }

    #[test]
    fn normalizers_trim_standardize_and_reject_invalid() {
        assert_eq!(
            normalize_required_text("make", "  Ford  ").expect("trim"),
            "Ford"
        );
        assert!(matches!(
            normalize_required_text("make", "   "),
            Err(RegistrationError::EmptyRequiredField("make"))
        ));
        assert_eq!(normalize_optional_text(Some("   ")), None);
        assert_eq!(
            normalize_optional_text(Some("  Acme Parts  ")),
            Some("Acme Parts".to_string())
        );
        assert_eq!(
            normalize_phone(" (555).123-4567 ").expect("phone"),
            "5551234567"
        );
        assert!(matches!(
            normalize_phone("555-123-456"),
            Err(RegistrationError::InvalidPhone(_))
        ));
        assert!(matches!(
            normalize_phone("555-ABC-4567"),
            Err(RegistrationError::InvalidPhone(_))
        ));
    }

    #[test]
    fn lifecycle_car_numbers_and_dynamic_fees() {
        let dir = TempDir::new().expect("temp dir");
        let mut db = ShowDatabase::create_new(&dir.path().join("show.sqlite")).expect("create db");

        let mut prices = ShowPrices {
            member_vehicle_fee_cents: 0,
            non_member_vehicle_fee_cents: 2500,
            booth_space_fee_cents: 5000,
            ..ShowPrices::default()
        };
        prices.tshirt_prices.insert(TShirtSize::M, 2000);
        prices.tshirt_prices.insert(TShirtSize::XXL, 2500);
        update_show_prices(&mut db, &prices).expect("update prices");

        let reg = create_person(
            &mut db,
            &sample_person(false),
            &InitialItems {
                vehicles: vec![VehicleInput {
                    year: 1967,
                    make: "Ford".to_string(),
                    model: "Mustang".to_string(),
                    is_featured: true,
                }],
                vendor_booths: vec![VendorBoothInput {
                    quantity: 2,
                    company_name: Some("  ".to_string()),
                    description: "Vintage parts".to_string(),
                }],
                tshirt_orders: vec![
                    TShirtOrderInput {
                        size: TShirtSize::M,
                        quantity: 1,
                    },
                    TShirtOrderInput {
                        size: TShirtSize::XXL,
                        quantity: 1,
                    },
                ],
            },
        )
        .expect("create person");
        assert_eq!(reg.person.phone.as_deref(), Some("5551234567"));
        assert_eq!(reg.person.email.as_deref(), Some("ada@example.com"));
        assert_eq!(reg.vendor_booths[0].company_name, None);
        assert_eq!(reg.vehicles[0].car_number, 1);
        assert_eq!(reg.fees_due_cents, 2500 + 2 * 5000 + 2000 + 2500);

        let updated = set_fees_paid(&mut db, reg.person.id, 20000).expect("set paid");
        assert_eq!(updated.refund_due_cents, 3000);

        let v2 = add_vehicle(
            &mut db,
            reg.person.id,
            &VehicleInput {
                year: 1970,
                make: "Chevy".to_string(),
                model: "Camaro".to_string(),
                is_featured: false,
            },
        )
        .expect("add v2");
        assert_eq!(v2.car_number, 2);

        assert_eq!(
            remove_vehicle(&mut db, v2.id).expect("remove v2"),
            RemoveOutcome::ItemRemoved
        );
        let v3 = add_vehicle(
            &mut db,
            reg.person.id,
            &VehicleInput {
                year: 1969,
                make: "Dodge".to_string(),
                model: "Charger".to_string(),
                is_featured: false,
            },
        )
        .expect("add v3");
        assert_eq!(v3.car_number, 3);

        delete_person(&mut db, reg.person.id).expect("cascade delete");
        assert!(list_people(&db).expect("list").is_empty());
    }

    #[test]
    fn fee_overflow_rolls_back_without_poisoning_db() {
        let dir = TempDir::new().expect("temp dir");
        let mut db = ShowDatabase::create_new(&dir.path().join("overflow.sqlite")).expect("db");
        let prices = ShowPrices {
            booth_space_fee_cents: 2,
            ..ShowPrices::default()
        };
        update_show_prices(&mut db, &prices).expect("set booth fee");

        let err = create_person(
            &mut db,
            &sample_person(false),
            &InitialItems {
                vendor_booths: vec![VendorBoothInput {
                    quantity: i64::MAX,
                    company_name: None,
                    description: "Overflow".to_string(),
                }],
                ..InitialItems::default()
            },
        )
        .expect_err("must reject fee overflow");
        assert!(matches!(err, RegistrationError::FeeOverflow));
        assert!(
            list_people(&db).expect("db stays readable").is_empty(),
            "overflow must roll back transaction"
        );
    }

    #[test]
    fn create_with_paid_and_save_registration_reconcile_items_and_preserve_car_numbers() {
        let dir = TempDir::new().expect("temp dir");
        let mut db = ShowDatabase::create_new(&dir.path().join("sync.sqlite")).expect("db");
        let mut prices = ShowPrices {
            member_vehicle_fee_cents: 1000,
            non_member_vehicle_fee_cents: 2500,
            booth_space_fee_cents: 5000,
            ..ShowPrices::default()
        };
        prices.tshirt_prices.insert(TShirtSize::M, 2000);
        prices.tshirt_prices.insert(TShirtSize::L, 2200);
        update_show_prices(&mut db, &prices).expect("set prices");

        let created = create_person_with_paid(
            &mut db,
            &sample_person(false),
            &InitialItems {
                vehicles: vec![
                    VehicleInput {
                        year: 1967,
                        make: "Ford".to_string(),
                        model: "Mustang".to_string(),
                        is_featured: false,
                    },
                    VehicleInput {
                        year: 1969,
                        make: "Chevy".to_string(),
                        model: "Camaro".to_string(),
                        is_featured: true,
                    },
                ],
                vendor_booths: vec![VendorBoothInput {
                    quantity: 1,
                    company_name: Some("Parts Co".to_string()),
                    description: "Chrome".to_string(),
                }],
                tshirt_orders: vec![TShirtOrderInput {
                    size: TShirtSize::M,
                    quantity: 2,
                }],
            },
            15000,
        )
        .expect("create with paid");
        assert_eq!(created.person.fees_paid_cents, 15000);
        assert_eq!(created.vehicles[0].car_number, 1);
        assert_eq!(created.vehicles[1].car_number, 2);
        assert_eq!(get_next_car_number(&db).expect("next car"), 3);

        // Update first vehicle (keeps car #1), remove second vehicle (retires #2),
        // add a third vehicle (gets #3), toggle membership, update booth & shirts, overpay.
        let mut updated_input = sample_person(true);
        updated_input.state = "FL".to_string();
        let saved = save_person_registration(
            &mut db,
            created.person.id,
            &updated_input,
            20000,
            &[
                VehicleSyncInput {
                    id: Some(created.vehicles[0].id),
                    input: VehicleInput {
                        year: 1968,
                        make: "Ford".to_string(),
                        model: "Mustang GT".to_string(),
                        is_featured: true,
                    },
                },
                VehicleSyncInput {
                    id: None,
                    input: VehicleInput {
                        year: 1970,
                        make: "Dodge".to_string(),
                        model: "Challenger".to_string(),
                        is_featured: false,
                    },
                },
            ],
            &[VendorBoothSyncInput {
                id: Some(created.vendor_booths[0].id),
                input: VendorBoothInput {
                    quantity: 2,
                    company_name: Some("  ".to_string()),
                    description: "Tools".to_string(),
                },
            }],
            &[TShirtOrderInput {
                size: TShirtSize::L,
                quantity: 1,
            }],
        )
        .expect("save registration")
        .expect("person still has items");

        assert_eq!(saved.person.state, "FL");
        assert!(saved.person.is_club_member);
        assert_eq!(saved.person.fees_paid_cents, 20000);
        assert_eq!(saved.vehicles.len(), 2);
        assert_eq!(saved.vehicles[0].car_number, 1);
        assert_eq!(saved.vehicles[0].model, "Mustang GT");
        assert_eq!(saved.vehicles[1].car_number, 3);
        assert_eq!(saved.vendor_booths[0].quantity, 2);
        assert_eq!(saved.vendor_booths[0].company_name, None);
        assert_eq!(saved.tshirt_orders.len(), 1);
        assert_eq!(saved.tshirt_orders[0].size, TShirtSize::L);
        assert_eq!(saved.fees_due_cents, 2 * 1000 + 2 * 5000 + 2200);
        assert_eq!(saved.refund_due_cents, 20000 - saved.fees_due_cents);
        assert_eq!(get_next_car_number(&db).expect("next car"), 4);

        // Saving with a bad new vehicle rolls back without consuming car #4.
        let err = save_person_registration(
            &mut db,
            created.person.id,
            &updated_input,
            0,
            &[
                VehicleSyncInput {
                    id: None,
                    input: VehicleInput {
                        year: 1971,
                        make: "Pontiac".to_string(),
                        model: "GTO".to_string(),
                        is_featured: false,
                    },
                },
                VehicleSyncInput {
                    id: None,
                    input: VehicleInput {
                        year: 99,
                        make: "Bad".to_string(),
                        model: "Car".to_string(),
                        is_featured: false,
                    },
                },
            ],
            &[],
            &[],
        )
        .expect_err("bad year must fail");
        assert!(matches!(err, RegistrationError::InvalidYear(99)));
        assert_eq!(get_next_car_number(&db).expect("car #4 unconsumed"), 4);
        assert_eq!(
            get_person(&db, created.person.id)
                .expect("still intact")
                .person
                .fees_paid_cents,
            20000
        );

        // Removing all items deletes the person and returns Ok(None).
        let deleted =
            save_person_registration(&mut db, created.person.id, &updated_input, 0, &[], &[], &[])
                .expect("empty save deletes");
        assert!(deleted.is_none());
        assert!(list_people(&db).expect("empty list").is_empty());
        assert_eq!(get_next_car_number(&db).expect("never reused"), 4);
    }

    #[test]
    fn save_registration_rejects_foreign_item_ids_and_negative_paid() {
        let dir = TempDir::new().expect("temp dir");
        let mut db = ShowDatabase::create_new(&dir.path().join("foreign.sqlite")).expect("db");
        let p1 = create_person(
            &mut db,
            &sample_person(false),
            &InitialItems {
                vehicles: vec![VehicleInput {
                    year: 1965,
                    make: "Ford".to_string(),
                    model: "Mustang".to_string(),
                    is_featured: false,
                }],
                ..InitialItems::default()
            },
        )
        .expect("p1");
        let p2 = create_person(
            &mut db,
            &sample_person(true),
            &InitialItems {
                vendor_booths: vec![VendorBoothInput {
                    quantity: 1,
                    company_name: None,
                    description: "Parts".to_string(),
                }],
                ..InitialItems::default()
            },
        )
        .expect("p2");

        let err = save_person_registration(
            &mut db,
            p2.person.id,
            &sample_person(true),
            0,
            &[VehicleSyncInput {
                id: Some(p1.vehicles[0].id),
                input: VehicleInput {
                    year: 1966,
                    make: "Ford".to_string(),
                    model: "Hijack".to_string(),
                    is_featured: false,
                },
            }],
            &[],
            &[],
        )
        .expect_err("must reject foreign vehicle id");
        assert!(matches!(err, RegistrationError::VehicleNotFound(_)));

        let err = create_person_with_paid(
            &mut db,
            &sample_person(false),
            &InitialItems {
                tshirt_orders: vec![TShirtOrderInput {
                    size: TShirtSize::S,
                    quantity: 1,
                }],
                ..InitialItems::default()
            },
            -1,
        )
        .expect_err("negative paid must fail");
        assert!(matches!(
            err,
            RegistrationError::NegativeAmount("fees_paid_cents", -1)
        ));
    }

    #[test]
    fn show_info_and_optional_contact_validation() {
        let dir = TempDir::new().expect("temp dir");
        let mut db = ShowDatabase::create_new(&dir.path().join("cfg.sqlite")).expect("db");

        // Defaults are all None.
        assert_eq!(
            get_show_info(&db).expect("default info"),
            ShowInfo::default()
        );

        // Valid single-day and multi-day configs persist trimmed name and ISO dates.
        let cfg = ShowConfig {
            info: ShowInfo {
                show_name: Some("  Summer Classic  ".to_string()),
                start_date: Some("2026-07-04".to_string()),
                end_date: Some("2026-07-04".to_string()),
            },
            prices: ShowPrices {
                member_vehicle_fee_cents: 1200,
                ..ShowPrices::default()
            },
        };
        update_show_config(&mut db, &cfg).expect("save single-day config");
        let loaded = get_show_config(&db).expect("load config");
        assert_eq!(loaded.info.show_name.as_deref(), Some("Summer Classic"));
        assert_eq!(loaded.info.start_date.as_deref(), Some("2026-07-04"));
        assert_eq!(loaded.info.end_date.as_deref(), Some("2026-07-04"));
        assert_eq!(loaded.prices.member_vehicle_fee_cents, 1200);

        // Blank name and dates clear back to NULL.
        let cleared = ShowInfo {
            show_name: Some("   ".to_string()),
            start_date: Some("".to_string()),
            end_date: None,
        };
        update_show_info(&mut db, &cleared).expect("clear info");
        assert_eq!(get_show_info(&db).expect("cleared"), ShowInfo::default());

        // Invalid date ranges and dates fail.
        assert!(matches!(
            update_show_info(
                &mut db,
                &ShowInfo {
                    show_name: None,
                    start_date: Some("2026-07-04".to_string()),
                    end_date: None,
                }
            ),
            Err(RegistrationError::IncompleteDateRange)
        ));
        assert!(matches!(
            update_show_info(
                &mut db,
                &ShowInfo {
                    show_name: None,
                    start_date: Some("2026-07-05".to_string()),
                    end_date: Some("2026-07-04".to_string()),
                }
            ),
            Err(RegistrationError::EndDateBeforeStartDate { .. })
        ));
        assert!(matches!(
            update_show_info(
                &mut db,
                &ShowInfo {
                    show_name: None,
                    start_date: Some("2026-02-29".to_string()),
                    end_date: Some("2026-03-01".to_string()),
                }
            ),
            Err(RegistrationError::InvalidDate("start_date", _))
        ));

        // Optional contact: phone-only and email-only succeed; both blank fails.
        let one_shirt = InitialItems {
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::M,
                quantity: 1,
            }],
            ..InitialItems::default()
        };
        let mut phone_only = sample_person(false);
        phone_only.email = Some("   ".to_string());
        let p_phone = create_person(&mut db, &phone_only, &one_shirt).expect("phone only");
        assert_eq!(p_phone.person.phone.as_deref(), Some("5551234567"));
        assert_eq!(p_phone.person.email, None);

        let mut email_only = sample_person(false);
        email_only.phone = Some("".to_string());
        let p_email = create_person(&mut db, &email_only, &one_shirt).expect("email only");
        assert_eq!(p_email.person.phone, None);
        assert_eq!(p_email.person.email.as_deref(), Some("ada@example.com"));

        let mut neither = sample_person(false);
        neither.phone = None;
        neither.email = Some("  ".to_string());
        assert!(matches!(
            create_person(&mut db, &neither, &one_shirt),
            Err(RegistrationError::MissingContactInfo)
        ));

        let mut bad_phone_with_email = sample_person(false);
        bad_phone_with_email.phone = Some("555-12".to_string());
        assert!(matches!(
            create_person(&mut db, &bad_phone_with_email, &one_shirt),
            Err(RegistrationError::InvalidPhone(_))
        ));
    }

    #[test]
    fn list_people_sorts_unicode_case_insensitively_with_id_tie_breaker() {
        let dir = TempDir::new().expect("temp dir");
        let mut db = ShowDatabase::create_new(&dir.path().join("list-ci.sqlite")).expect("db");
        let items = InitialItems {
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::M,
                quantity: 1,
            }],
            ..InitialItems::default()
        };
        let mut ids = Vec::new();
        for (first, last) in [
            ("Zoe", "françois"),
            ("Bob", "Adams"),
            ("bob", "Adams"),
            ("Alice", "adams"),
            ("zack", "élodie"),
            ("Anna", "Élodie"),
            ("Carl", "äcker"),
            ("Ben", "Äcker"),
        ] {
            let mut input = sample_person(false);
            input.first_name = first.to_string();
            input.last_name = last.to_string();
            ids.push(
                create_person(&mut db, &input, &items)
                    .expect("create")
                    .person
                    .id,
            );
        }

        let ordered: Vec<i64> = list_people(&db)
            .expect("list_people")
            .into_iter()
            .map(|r| r.person.id)
            .collect();
        assert_eq!(
            ordered,
            vec![
                ids[3], ids[1], ids[2], ids[0], ids[7], ids[6], ids[5], ids[4]
            ]
        );
    }
}
