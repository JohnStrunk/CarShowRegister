//! RFC 4180 CSV export for registered vehicles.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::people_table::cmp_text_ci;
use crate::person_form::{state_code_for_index, state_index_for_stored};
use crate::registration::PersonRegistration;

/// Default filename pre-filled in the registered vehicles CSV save dialog.
pub const DEFAULT_VEHICLES_CSV_FILENAME: &str = "registered-vehicles.csv";

/// Exact header row columns for the registered vehicles CSV export.
pub const VEHICLES_CSV_HEADERS: [&str; 12] = [
    "Last Name",
    "First Name",
    "Phone Number",
    "Address",
    "City",
    "State",
    "Zip Code",
    "Email",
    "Make",
    "Year",
    "Model",
    "Member",
];

/// Returns `path` unchanged if it already ends with `.csv` (ASCII case-insensitive),
/// or appends `.csv` to the filename without replacing existing dot-separated segments.
pub fn ensure_csv_extension(path: &Path) -> PathBuf {
    let has_csv_ext = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"));
    if has_csv_ext {
        path.to_path_buf()
    } else {
        let mut out: OsString = path.as_os_str().to_os_string();
        out.push(".csv");
        PathBuf::from(out)
    }
}

/// Normalizes a stored state name or 2-letter code to its uppercase 2-letter USPS code.
pub fn normalize_state_code(state: &str) -> String {
    state_index_for_stored(state)
        .and_then(state_code_for_index)
        .map_or_else(|| state.trim().to_string(), str::to_string)
}

/// Escapes a single CSV field according to RFC 4180.
pub fn escape_csv_field(value: &str) -> String {
    if value.contains([',', '"', '\r', '\n']) {
        let mut out = String::with_capacity(value.len() + 2);
        out.push('"');
        for ch in value.chars() {
            if ch == '"' {
                out.push('"');
            }
            out.push(ch);
        }
        out.push('"');
        out
    } else {
        value.to_string()
    }
}

/// Counts total registered vehicles across all registrations.
pub fn count_registered_vehicles(registrations: &[PersonRegistration]) -> usize {
    registrations.iter().map(|r| r.vehicles.len()).sum()
}

/// Builds a UTF-8 RFC 4180 CSV document containing one row per registered vehicle,
/// sorted case-insensitively by owner `Last Name`, then `First Name`, with deterministic
/// tie-breakers (`last_name`, `first_name`, `car_number`, `vehicle.id`).
///
/// Returns `(csv_contents, exported_vehicle_count)`.
pub fn build_vehicles_csv(registrations: &[PersonRegistration]) -> (String, usize) {
    let mut rows: Vec<(&crate::registration::Person, &crate::registration::Vehicle)> =
        registrations
            .iter()
            .flat_map(|reg| reg.vehicles.iter().map(move |v| (&reg.person, v)))
            .collect();

    rows.sort_by(|(p_a, v_a), (p_b, v_b)| {
        cmp_text_ci(&p_a.last_name, &p_b.last_name)
            .then_with(|| cmp_text_ci(&p_a.first_name, &p_b.first_name))
            .then_with(|| p_a.last_name.cmp(&p_b.last_name))
            .then_with(|| p_a.first_name.cmp(&p_b.first_name))
            .then_with(|| v_a.car_number.cmp(&v_b.car_number))
            .then_with(|| v_a.id.cmp(&v_b.id))
    });

    let mut out = String::new();
    push_csv_row(&mut out, &VEHICLES_CSV_HEADERS);

    for (person, vehicle) in &rows {
        let phone = person.phone.as_deref().unwrap_or("");
        let email = person.email.as_deref().unwrap_or("");
        let state = normalize_state_code(&person.state);
        let year = vehicle.year.to_string();
        let member = if person.is_club_member { "X" } else { "" };

        let fields = [
            person.last_name.as_str(),
            person.first_name.as_str(),
            phone,
            person.street_address.as_str(),
            person.city.as_str(),
            state.as_str(),
            person.zip.as_str(),
            email,
            vehicle.make.as_str(),
            year.as_str(),
            vehicle.model.as_str(),
            member,
        ];
        push_csv_row(&mut out, &fields);
    }

    (out, rows.len())
}

fn push_csv_row(out: &mut String, fields: &[&str]) {
    for (idx, field) in fields.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&escape_csv_field(field));
    }
    out.push_str("\r\n");
}

/// Ensures the `.csv` extension, builds the registered vehicles CSV, and writes it to disk
/// (overwriting any existing file at the resolved path).
///
/// Returns `(resolved_path, exported_vehicle_count)` on success.
pub fn write_vehicles_csv_file(
    path: &Path,
    registrations: &[PersonRegistration],
) -> Result<(PathBuf, usize), String> {
    let resolved = ensure_csv_extension(path);
    let (csv, count) = build_vehicles_csv(registrations);
    std::fs::write(&resolved, csv.as_bytes())
        .map_err(|err| format!("Could not write CSV file '{}': {err}", resolved.display()))?;
    Ok((resolved, count))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registration::{Person, Vehicle};
    use tempfile::TempDir;

    fn sample_person(
        id: i64,
        first: &str,
        last: &str,
        state: &str,
        phone: Option<&str>,
        email: Option<&str>,
        is_member: bool,
    ) -> Person {
        Person {
            id,
            first_name: first.to_string(),
            last_name: last.to_string(),
            street_address: "1 Main St".to_string(),
            city: "Cocoa".to_string(),
            state: state.to_string(),
            zip: "32922".to_string(),
            phone: phone.map(str::to_string),
            email: email.map(str::to_string),
            is_club_member: is_member,
            fees_paid_cents: 0,
        }
    }

    fn sample_vehicle(
        id: i64,
        person_id: i64,
        car_number: i64,
        year: i64,
        make: &str,
        model: &str,
    ) -> Vehicle {
        Vehicle {
            id,
            person_id,
            car_number,
            year,
            make: make.to_string(),
            model: model.to_string(),
            is_featured: false,
        }
    }

    #[test]
    fn ensure_csv_extension_handles_dots_and_case() {
        assert_eq!(
            ensure_csv_extension(Path::new("export")),
            Path::new("export.csv")
        );
        assert_eq!(
            ensure_csv_extension(Path::new("show.2026")),
            Path::new("show.2026.csv")
        );
        assert_eq!(
            ensure_csv_extension(Path::new("already.csv")),
            Path::new("already.csv")
        );
        assert_eq!(
            ensure_csv_extension(Path::new("UPPER.CSV")),
            Path::new("UPPER.CSV")
        );
    }

    #[test]
    fn escape_csv_field_follows_rfc4180() {
        assert_eq!(escape_csv_field("Plain"), "Plain");
        assert_eq!(escape_csv_field("a, b"), "\"a, b\"");
        assert_eq!(escape_csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(escape_csv_field("line1\nline2"), "\"line1\nline2\"");
        assert_eq!(escape_csv_field("line1\rline2"), "\"line1\rline2\"");
    }

    #[test]
    fn build_vehicles_csv_sorts_and_formats_fields() {
        let regs = vec![
            PersonRegistration {
                person: sample_person(1, "Bob", "Smith", "Florida", Some("3215550100"), None, true),
                vehicles: vec![
                    sample_vehicle(2, 1, 2, 1970, "Pontiac", "GTO"),
                    sample_vehicle(1, 1, 1, 1957, "Buick", "Roadmaster"),
                ],
                vendor_booths: vec![],
                tshirt_orders: vec![],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: sample_person(
                    2,
                    "clara",
                    "adams",
                    "tx",
                    None,
                    Some("clara@example.com"),
                    false,
                ),
                vehicles: vec![sample_vehicle(3, 2, 3, 1969, "Chevy", "Camaro, \"SS\"")],
                vendor_booths: vec![],
                tshirt_orders: vec![],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: sample_person(3, "Aaron", "Adams", "FL", Some("5125550199"), None, true),
                vehicles: vec![],
                vendor_booths: vec![],
                tshirt_orders: vec![],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
        ];

        let (csv, count) = build_vehicles_csv(&regs);
        assert_eq!(count, 3);
        let expected = concat!(
            "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
            "adams,clara,,1 Main St,Cocoa,TX,32922,clara@example.com,Chevy,1969,\"Camaro, \"\"SS\"\"\",\r\n",
            "Smith,Bob,3215550100,1 Main St,Cocoa,FL,32922,,Buick,1957,Roadmaster,X\r\n",
            "Smith,Bob,3215550100,1 Main St,Cocoa,FL,32922,,Pontiac,1970,GTO,X\r\n",
        );
        assert_eq!(csv, expected);
    }

    #[test]
    fn write_vehicles_csv_file_appends_ext_and_overwrites() {
        let dir = TempDir::new().expect("tempdir");
        let target_no_ext = dir.path().join("my.show");
        let (written, count) = write_vehicles_csv_file(&target_no_ext, &[]).expect("write empty");
        assert_eq!(written, dir.path().join("my.show.csv"));
        assert_eq!(count, 0);

        let regs = vec![PersonRegistration {
            person: sample_person(1, "Jane", "Doe", "FL", Some("3215550123"), None, false),
            vehicles: vec![sample_vehicle(1, 1, 1, 1966, "Ford", "Mustang")],
            vendor_booths: vec![],
            tshirt_orders: vec![],
            fees_due_cents: 0,
            refund_due_cents: 0,
        }];
        let (overwritten, count2) =
            write_vehicles_csv_file(&written, &regs).expect("overwrite csv");
        assert_eq!(overwritten, written);
        assert_eq!(count2, 1);
        let contents = std::fs::read_to_string(&written).expect("read csv");
        assert!(contents.contains("Doe,Jane,3215550123"));
    }

    #[test]
    fn write_vehicles_csv_file_returns_error_on_directory() {
        let dir = TempDir::new().expect("tempdir");
        let bad_path = dir.path().join("blocked.csv");
        std::fs::create_dir_all(&bad_path).expect("mkdir");
        let err = write_vehicles_csv_file(&bad_path, &[]).expect_err("must fail on directory");
        assert!(err.contains("Could not write CSV file"));
    }
}
