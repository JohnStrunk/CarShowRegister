//! Pure view-model state, validation, phone formatting, and state lookup for the Person dialog.

use crate::config_form::{capitalize_words, format_cents, parse_dollars_to_cents};
use crate::people_table::{format_due_usd, format_usd};
use crate::registration::{
    InitialItems, PersonInput, PersonRegistration, RegistrationError, ShowPrices, TShirtOrderInput,
    TShirtSize, VehicleInput, VehicleSyncInput, VendorBoothInput, VendorBoothSyncInput,
    normalize_optional_phone, normalize_optional_text, normalize_phone,
};

/// All 50 US states plus the District of Columbia, sorted alphabetically by full name.
pub const US_STATES: [(&str, &str); 51] = [
    ("Alabama", "AL"),
    ("Alaska", "AK"),
    ("Arizona", "AZ"),
    ("Arkansas", "AR"),
    ("California", "CA"),
    ("Colorado", "CO"),
    ("Connecticut", "CT"),
    ("Delaware", "DE"),
    ("District of Columbia", "DC"),
    ("Florida", "FL"),
    ("Georgia", "GA"),
    ("Hawaii", "HI"),
    ("Idaho", "ID"),
    ("Illinois", "IL"),
    ("Indiana", "IN"),
    ("Iowa", "IA"),
    ("Kansas", "KS"),
    ("Kentucky", "KY"),
    ("Louisiana", "LA"),
    ("Maine", "ME"),
    ("Maryland", "MD"),
    ("Massachusetts", "MA"),
    ("Michigan", "MI"),
    ("Minnesota", "MN"),
    ("Mississippi", "MS"),
    ("Missouri", "MO"),
    ("Montana", "MT"),
    ("Nebraska", "NE"),
    ("Nevada", "NV"),
    ("New Hampshire", "NH"),
    ("New Jersey", "NJ"),
    ("New Mexico", "NM"),
    ("New York", "NY"),
    ("North Carolina", "NC"),
    ("North Dakota", "ND"),
    ("Ohio", "OH"),
    ("Oklahoma", "OK"),
    ("Oregon", "OR"),
    ("Pennsylvania", "PA"),
    ("Rhode Island", "RI"),
    ("South Carolina", "SC"),
    ("South Dakota", "SD"),
    ("Tennessee", "TN"),
    ("Texas", "TX"),
    ("Utah", "UT"),
    ("Vermont", "VT"),
    ("Virginia", "VA"),
    ("Washington", "WA"),
    ("West Virginia", "WV"),
    ("Wisconsin", "WI"),
    ("Wyoming", "WY"),
];

/// Default state dropdown index (Florida / `FL`).
pub const DEFAULT_STATE_INDEX: usize = 9;

/// Returns the ordered list of full state names for the dropdown.
pub fn state_names() -> Vec<&'static str> {
    US_STATES.iter().map(|(name, _)| *name).collect()
}

/// Returns the 2-letter USPS code for a state dropdown index.
pub fn state_code_for_index(index: usize) -> Option<&'static str> {
    US_STATES.get(index).map(|(_, code)| *code)
}

/// Maps a stored 2-letter USPS code or full state name (case-insensitive) to its dropdown index.
pub fn state_index_for_stored(stored: &str) -> Option<usize> {
    let trimmed = stored.trim();
    US_STATES.iter().position(|(name, code)| {
        code.eq_ignore_ascii_case(trimmed) || name.eq_ignore_ascii_case(trimmed)
    })
}

/// Returns the dropdown index of the first state whose name begins with `ch`
/// (ASCII case-insensitive), or `None` if no state matches.
pub fn state_index_for_first_letter(ch: char) -> Option<usize> {
    if !ch.is_ascii_alphabetic() {
        return None;
    }
    let target = ch.to_ascii_lowercase();
    US_STATES.iter().position(|(name, _)| {
        name.chars()
            .next()
            .is_some_and(|first| first.to_ascii_lowercase() == target)
    })
}

/// Formats a standardized 10-digit ASCII phone string as `XXX-XXX-XXXX`.
pub fn format_phone_dashes(ten_digits: &str) -> String {
    if ten_digits.len() == 10 && ten_digits.bytes().all(|b| b.is_ascii_digit()) {
        format!(
            "{}-{}-{}",
            &ten_digits[0..3],
            &ten_digits[3..6],
            &ten_digits[6..10]
        )
    } else {
        ten_digits.to_string()
    }
}

/// Validates a phone input string and normalizes it to `XXX-XXX-XXXX`.
pub fn normalize_phone_display(raw: &str) -> Result<String, RegistrationError> {
    let digits = normalize_phone(raw)?;
    Ok(format_phone_dashes(&digits))
}

/// Validates an email address matching `user@domain.tld`.
///
/// Requires trimmed input with no whitespace, exactly one `@`, a non-empty local part,
/// a domain with at least one `.` and non-empty segments, and a final segment containing
/// at least one ASCII letter.
pub fn is_valid_email(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return false;
    };
    if local.is_empty() || domain.contains('@') || !domain.contains('.') {
        return false;
    }
    let segments: Vec<&str> = domain.split('.').collect();
    if segments.iter().any(|s| s.is_empty()) {
        return false;
    }
    segments
        .last()
        .is_some_and(|tld| tld.bytes().any(|b| b.is_ascii_alphabetic()))
}

/// Validates a US ZIP code in 5-digit (`12345`) or ZIP+4 (`12345-6789`) format.
pub fn is_valid_zip(raw: &str) -> bool {
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();
    match bytes.len() {
        5 => bytes.iter().all(u8::is_ascii_digit),
        10 => {
            bytes[5] == b'-'
                && bytes[0..5].iter().all(u8::is_ascii_digit)
                && bytes[6..10].iter().all(u8::is_ascii_digit)
        }
        _ => false,
    }
}

fn parse_vehicle_year(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if trimmed.len() != 4 || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year: i64 = trimmed.parse().ok()?;
    (1000..=9999).contains(&year).then_some(year)
}

fn parse_positive_int(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let val: i64 = trimmed.parse().ok()?;
    (val >= 1).then_some(val)
}

fn parse_non_negative_int(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Some(0);
    }
    if !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    trimmed.parse().ok()
}

/// Identifies editable text fields in the Person dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PersonTextField {
    FirstName = 0,
    LastName = 1,
    StreetAddress = 2,
    City = 3,
    Zip = 4,
    Phone = 5,
    Email = 6,
    FeesPaid = 7,
}

impl PersonTextField {
    /// Converts a Slint field index (`0..=7`) to a `PersonTextField`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::FirstName),
            1 => Some(Self::LastName),
            2 => Some(Self::StreetAddress),
            3 => Some(Self::City),
            4 => Some(Self::Zip),
            5 => Some(Self::Phone),
            6 => Some(Self::Email),
            7 => Some(Self::FeesPaid),
            _ => None,
        }
    }
}

/// Identifies editable text fields in a vehicle row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VehicleField {
    Year = 0,
    Make = 1,
    Model = 2,
}

impl VehicleField {
    /// Converts a Slint field index (`0..=2`) to a `VehicleField`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Year),
            1 => Some(Self::Make),
            2 => Some(Self::Model),
            _ => None,
        }
    }
}

/// Identifies editable text fields in a vendor booth row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoothField {
    Quantity = 0,
    CompanyName = 1,
    Description = 2,
}

impl BoothField {
    /// Converts a Slint field index (`0..=2`) to a `BoothField`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Quantity),
            1 => Some(Self::CompanyName),
            2 => Some(Self::Description),
            _ => None,
        }
    }
}

/// Whether the Person dialog is creating a new person or editing an existing one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonDialogMode {
    Add,
    Edit { person_id: i64 },
}

/// Buffered vehicle row inside the Person dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehicleFormRow {
    pub id: Option<i64>,
    pub car_number: Option<i64>,
    pub year: String,
    pub year_invalid: bool,
    pub make: String,
    pub make_invalid: bool,
    pub model: String,
    pub model_invalid: bool,
    pub is_featured: bool,
}

impl VehicleFormRow {
    fn new_empty() -> Self {
        Self {
            id: None,
            car_number: None,
            year: String::new(),
            year_invalid: false,
            make: String::new(),
            make_invalid: false,
            model: String::new(),
            model_invalid: false,
            is_featured: false,
        }
    }

    /// Display text for the read-only car number cell.
    pub fn car_number_label(&self) -> String {
        match self.car_number {
            Some(n) => format!("#{n}"),
            None => "Pending".to_string(),
        }
    }
}

/// Buffered vendor booth row inside the Person dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoothFormRow {
    pub id: Option<i64>,
    pub quantity: String,
    pub quantity_invalid: bool,
    pub company_name: String,
    pub description: String,
    pub description_invalid: bool,
}

impl BoothFormRow {
    fn new_empty() -> Self {
        Self {
            id: None,
            quantity: "1".to_string(),
            quantity_invalid: false,
            company_name: String::new(),
            description: String::new(),
            description_invalid: false,
        }
    }
}

/// Validated payload produced by `PersonFormState::validate_all`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidatedPersonSave {
    Create {
        person: PersonInput,
        items: InitialItems,
        fees_paid_cents: i64,
    },
    Update {
        person_id: i64,
        person: PersonInput,
        fees_paid_cents: i64,
        vehicles: Vec<VehicleSyncInput>,
        booths: Vec<VendorBoothSyncInput>,
        tshirts: Vec<TShirtOrderInput>,
    },
    DeletePerson(i64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VehicleSnapshot {
    id: Option<i64>,
    car_number: Option<i64>,
    year: String,
    make: String,
    model: String,
    is_featured: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PersonSnapshot {
    first_name: String,
    last_name: String,
    street_address: String,
    city: String,
    state_index: usize,
    zip: String,
    phone_text: String,
    email: String,
    is_club_member: bool,
    fees_paid_text: String,
    vehicles: Vec<VehicleSnapshot>,
    booths: Vec<(Option<i64>, String, String, String)>,
    tshirt_qtys: [String; 6],
}

/// Buffered view-model state for the Add/Edit Person dialog.
#[derive(Debug, Clone)]
pub struct PersonFormState {
    mode: PersonDialogMode,
    prices: ShowPrices,
    baseline: PersonSnapshot,

    pub first_name: String,
    pub first_name_invalid: bool,
    pub last_name: String,
    pub last_name_invalid: bool,
    pub street_address: String,
    pub street_address_invalid: bool,
    pub city: String,
    pub city_invalid: bool,
    pub state_index: usize,
    pub zip: String,
    pub zip_invalid: bool,
    pub phone: String,
    pub phone_invalid: bool,
    pub email: String,
    pub email_invalid: bool,
    pub is_club_member: bool,
    pub fees_paid: String,
    pub fees_paid_invalid: bool,

    pub vehicles: Vec<VehicleFormRow>,
    pub booths: Vec<BoothFormRow>,
    pub tshirt_qtys: [String; 6],
    pub tshirt_invalid: [bool; 6],

    pub owed_cents: i128,
    pub due_cents: i128,
    pub owed_text: String,
    pub due_text: String,
    pub is_overpaid: bool,
}

impl PersonFormState {
    /// Initializes a blank Add Person dialog defaulting to Florida and `$0` fees.
    pub fn new_add(prices: ShowPrices) -> Self {
        let baseline = PersonSnapshot {
            first_name: String::new(),
            last_name: String::new(),
            street_address: String::new(),
            city: String::new(),
            state_index: DEFAULT_STATE_INDEX,
            zip: String::new(),
            phone_text: String::new(),
            email: String::new(),
            is_club_member: false,
            fees_paid_text: "0".to_string(),
            vehicles: Vec::new(),
            booths: Vec::new(),
            tshirt_qtys: std::array::from_fn(|_| String::new()),
        };
        let mut state = Self {
            mode: PersonDialogMode::Add,
            prices,
            baseline,
            first_name: String::new(),
            first_name_invalid: false,
            last_name: String::new(),
            last_name_invalid: false,
            street_address: String::new(),
            street_address_invalid: false,
            city: String::new(),
            city_invalid: false,
            state_index: DEFAULT_STATE_INDEX,
            zip: String::new(),
            zip_invalid: false,
            phone: String::new(),
            phone_invalid: false,
            email: String::new(),
            email_invalid: false,
            is_club_member: false,
            fees_paid: "0".to_string(),
            fees_paid_invalid: false,
            vehicles: Vec::new(),
            booths: Vec::new(),
            tshirt_qtys: std::array::from_fn(|_| String::new()),
            tshirt_invalid: [false; 6],
            owed_cents: 0,
            due_cents: 0,
            owed_text: "$0".to_string(),
            due_text: "$0".to_string(),
            is_overpaid: false,
        };
        state.recalculate_fees();
        state
    }

    /// Initializes an Edit Person dialog populated from a persisted `PersonRegistration`.
    pub fn from_registration(reg: &PersonRegistration, prices: ShowPrices) -> Self {
        let state_index = state_index_for_stored(&reg.person.state).unwrap_or(DEFAULT_STATE_INDEX);
        let phone = reg
            .person
            .phone
            .as_deref()
            .map(|p| normalize_phone_display(p).unwrap_or_else(|_| format_phone_dashes(p)))
            .unwrap_or_default();
        let email = reg.person.email.clone().unwrap_or_default();
        let fees_paid = format_cents(reg.person.fees_paid_cents);

        let vehicles: Vec<VehicleFormRow> = reg
            .vehicles
            .iter()
            .map(|v| VehicleFormRow {
                id: Some(v.id),
                car_number: Some(v.car_number),
                year: v.year.to_string(),
                year_invalid: false,
                make: v.make.clone(),
                make_invalid: false,
                model: v.model.clone(),
                model_invalid: false,
                is_featured: v.is_featured,
            })
            .collect();

        let booths: Vec<BoothFormRow> = reg
            .vendor_booths
            .iter()
            .map(|b| BoothFormRow {
                id: Some(b.id),
                quantity: b.quantity.to_string(),
                quantity_invalid: false,
                company_name: b.company_name.clone().unwrap_or_default(),
                description: b.description.clone(),
                description_invalid: false,
            })
            .collect();

        let mut tshirt_qtys: [String; 6] = std::array::from_fn(|_| String::new());
        for order in &reg.tshirt_orders {
            if order.quantity > 0
                && let Some(idx) = TShirtSize::ALL.iter().position(|&s| s == order.size)
            {
                tshirt_qtys[idx] = order.quantity.to_string();
            }
        }

        let mut state = Self {
            mode: PersonDialogMode::Edit {
                person_id: reg.person.id,
            },
            prices,
            baseline: PersonSnapshot {
                first_name: reg.person.first_name.clone(),
                last_name: reg.person.last_name.clone(),
                street_address: reg.person.street_address.clone(),
                city: reg.person.city.clone(),
                state_index,
                zip: reg.person.zip.clone(),
                phone_text: phone.clone(),
                email: email.clone(),
                is_club_member: reg.person.is_club_member,
                fees_paid_text: fees_paid.clone(),
                vehicles: vehicles
                    .iter()
                    .map(|v| VehicleSnapshot {
                        id: v.id,
                        car_number: v.car_number,
                        year: v.year.clone(),
                        make: v.make.clone(),
                        model: v.model.clone(),
                        is_featured: v.is_featured,
                    })
                    .collect(),
                booths: booths
                    .iter()
                    .map(|b| {
                        (
                            b.id,
                            b.quantity.clone(),
                            b.company_name.clone(),
                            b.description.clone(),
                        )
                    })
                    .collect(),
                tshirt_qtys: tshirt_qtys.clone(),
            },
            first_name: reg.person.first_name.clone(),
            first_name_invalid: false,
            last_name: reg.person.last_name.clone(),
            last_name_invalid: false,
            street_address: reg.person.street_address.clone(),
            street_address_invalid: false,
            city: reg.person.city.clone(),
            city_invalid: false,
            state_index,
            zip: reg.person.zip.clone(),
            zip_invalid: false,
            phone,
            phone_invalid: false,
            email,
            email_invalid: false,
            is_club_member: reg.person.is_club_member,
            fees_paid,
            fees_paid_invalid: false,
            vehicles,
            booths,
            tshirt_qtys,
            tshirt_invalid: [false; 6],
            owed_cents: 0,
            due_cents: 0,
            owed_text: "$0".to_string(),
            due_text: "$0".to_string(),
            is_overpaid: false,
        };
        state.recalculate_fees();
        state
    }

    /// Returns the dialog mode (`Add` or `Edit`).
    pub const fn mode(&self) -> PersonDialogMode {
        self.mode
    }

    /// Returns the dialog heading text.
    pub const fn title(&self) -> &'static str {
        match self.mode {
            PersonDialogMode::Add => "Add Person",
            PersonDialogMode::Edit { .. } => "Edit Person",
        }
    }

    fn refresh_contact_validity(&mut self) {
        let phone_blank = self.phone.trim().is_empty();
        let email_blank = self.email.trim().is_empty();
        if phone_blank && email_blank {
            self.phone_invalid = true;
            self.email_invalid = true;
        } else {
            self.phone_invalid = !phone_blank && normalize_phone(&self.phone).is_err();
            self.email_invalid = !email_blank && !is_valid_email(&self.email);
        }
    }

    /// Updates a text field and refreshes its invalid flag and live fee totals.
    pub fn set_text_field(&mut self, field: PersonTextField, value: String) {
        match field {
            PersonTextField::FirstName => {
                self.first_name_invalid = value.trim().is_empty();
                self.first_name = value;
            }
            PersonTextField::LastName => {
                self.last_name_invalid = value.trim().is_empty();
                self.last_name = value;
            }
            PersonTextField::StreetAddress => {
                self.street_address_invalid = value.trim().is_empty();
                self.street_address = value;
            }
            PersonTextField::City => {
                self.city_invalid = value.trim().is_empty();
                self.city = value;
            }
            PersonTextField::Zip => {
                self.zip_invalid = !is_valid_zip(&value);
                self.zip = value;
            }
            PersonTextField::Phone => {
                self.phone = value;
                self.refresh_contact_validity();
            }
            PersonTextField::Email => {
                self.email = value;
                self.refresh_contact_validity();
            }
            PersonTextField::FeesPaid => {
                self.fees_paid_invalid = parse_dollars_to_cents(&value).is_err();
                self.fees_paid = value;
                self.recalculate_fees();
            }
        }
    }

    /// Applies field-specific normalization on blur (word capitalization for name,
    /// address, and city fields; phone formatting; currency formatting).
    pub fn blur_text_field(&mut self, field: PersonTextField) {
        match field {
            PersonTextField::FirstName => {
                self.first_name = capitalize_words(&self.first_name);
                self.first_name_invalid = self.first_name.trim().is_empty();
            }
            PersonTextField::LastName => {
                self.last_name = capitalize_words(&self.last_name);
                self.last_name_invalid = self.last_name.trim().is_empty();
            }
            PersonTextField::StreetAddress => {
                self.street_address = capitalize_words(&self.street_address);
                self.street_address_invalid = self.street_address.trim().is_empty();
            }
            PersonTextField::City => {
                self.city = capitalize_words(&self.city);
                self.city_invalid = self.city.trim().is_empty();
            }
            PersonTextField::Phone => self.blur_phone(),
            PersonTextField::FeesPaid => self.blur_fees_paid(),
            PersonTextField::Zip | PersonTextField::Email => {}
        }
    }

    /// Normalizes the phone number to `XXX-XXX-XXXX` when valid on blur.
    pub fn blur_phone(&mut self) {
        if self.phone.trim().is_empty() {
            self.phone.clear();
        } else if let Ok(formatted) = normalize_phone_display(&self.phone) {
            self.phone = formatted;
        }
        self.refresh_contact_validity();
    }

    /// Normalizes the amount paid to whole dollars (or two decimal places for non-zero cents)
    /// when valid on blur.
    pub fn blur_fees_paid(&mut self) {
        match parse_dollars_to_cents(&self.fees_paid) {
            Ok(cents) => {
                self.fees_paid = format_cents(cents);
                self.fees_paid_invalid = false;
            }
            Err(_) => {
                self.fees_paid_invalid = true;
            }
        }
        self.recalculate_fees();
    }

    /// Updates the selected state dropdown index.
    pub fn set_state_index(&mut self, index: usize) {
        if index < US_STATES.len() {
            self.state_index = index;
        }
    }

    /// Updates club membership status and recalculates fees due immediately.
    pub fn set_club_member(&mut self, is_club_member: bool) {
        self.is_club_member = is_club_member;
        self.recalculate_fees();
    }

    /// Appends a blank vehicle row and recalculates fees.
    pub fn add_vehicle(&mut self) {
        self.vehicles.push(VehicleFormRow::new_empty());
        self.recalculate_fees();
    }

    /// Removes the vehicle row at `index` and recalculates fees.
    pub fn remove_vehicle(&mut self, index: usize) {
        if index < self.vehicles.len() {
            self.vehicles.remove(index);
            self.recalculate_fees();
        }
    }

    /// Updates a text field on a vehicle row.
    pub fn set_vehicle_field(&mut self, index: usize, field: VehicleField, value: String) {
        let Some(row) = self.vehicles.get_mut(index) else {
            return;
        };
        match field {
            VehicleField::Year => {
                row.year_invalid = parse_vehicle_year(&value).is_none();
                row.year = value;
            }
            VehicleField::Make => {
                row.make_invalid = value.trim().is_empty();
                row.make = value;
            }
            VehicleField::Model => {
                row.model_invalid = value.trim().is_empty();
                row.model = value;
            }
        }
    }

    /// Capitalizes the first letter of each word for vehicle Make and Model on blur.
    pub fn blur_vehicle_field(&mut self, index: usize, field: VehicleField) {
        let Some(row) = self.vehicles.get_mut(index) else {
            return;
        };
        match field {
            VehicleField::Make => {
                row.make = capitalize_words(&row.make);
                row.make_invalid = row.make.trim().is_empty();
            }
            VehicleField::Model => {
                row.model = capitalize_words(&row.model);
                row.model_invalid = row.model.trim().is_empty();
            }
            VehicleField::Year => {}
        }
    }

    /// Toggles the featured flag on a vehicle row.
    pub fn set_vehicle_featured(&mut self, index: usize, is_featured: bool) {
        if let Some(row) = self.vehicles.get_mut(index) {
            row.is_featured = is_featured;
        }
    }

    /// Appends a blank vendor booth row (quantity `"1"`) and recalculates fees.
    pub fn add_booth(&mut self) {
        self.booths.push(BoothFormRow::new_empty());
        self.recalculate_fees();
    }

    /// Removes the vendor booth row at `index` and recalculates fees.
    pub fn remove_booth(&mut self, index: usize) {
        if index < self.booths.len() {
            self.booths.remove(index);
            self.recalculate_fees();
        }
    }

    /// Updates a text field on a vendor booth row and recalculates fees for quantity edits.
    pub fn set_booth_field(&mut self, index: usize, field: BoothField, value: String) {
        let Some(row) = self.booths.get_mut(index) else {
            return;
        };
        match field {
            BoothField::Quantity => {
                row.quantity_invalid = parse_positive_int(&value).is_none();
                row.quantity = value;
                self.recalculate_fees();
            }
            BoothField::CompanyName => {
                row.company_name = value;
            }
            BoothField::Description => {
                row.description_invalid = value.trim().is_empty();
                row.description = value;
            }
        }
    }

    /// Capitalizes the first letter of each word for vendor booth Company Name on blur.
    pub fn blur_booth_field(&mut self, index: usize, field: BoothField) {
        let Some(row) = self.booths.get_mut(index) else {
            return;
        };
        if field == BoothField::CompanyName {
            row.company_name = capitalize_words(&row.company_name);
        }
    }

    /// Updates the quantity text for a t-shirt size index (`0..=5`) and recalculates fees.
    pub fn set_tshirt_qty(&mut self, size_index: usize, value: String) {
        if size_index < 6 {
            self.tshirt_invalid[size_index] = parse_non_negative_int(&value).is_none();
            self.tshirt_qtys[size_index] = value;
            self.recalculate_fees();
        }
    }

    /// Normalizes a t-shirt quantity on blur: zero and blank become `""`, positive
    /// integers are formatted canonically, and invalid values remain flagged.
    pub fn blur_tshirt_qty(&mut self, size_index: usize) {
        if size_index >= 6 {
            return;
        }
        match parse_non_negative_int(&self.tshirt_qtys[size_index]) {
            Some(0) => {
                self.tshirt_qtys[size_index].clear();
                self.tshirt_invalid[size_index] = false;
            }
            Some(qty) => {
                self.tshirt_qtys[size_index] = qty.to_string();
                self.tshirt_invalid[size_index] = false;
            }
            None => {
                self.tshirt_invalid[size_index] = true;
            }
        }
        self.recalculate_fees();
    }

    /// Recalculates live read-only `owed_text`, `due_text`, and `is_overpaid`.
    pub fn recalculate_fees(&mut self) {
        let vehicle_unit = if self.is_club_member {
            i128::from(self.prices.member_vehicle_fee_cents)
        } else {
            i128::from(self.prices.non_member_vehicle_fee_cents)
        };
        let vehicle_total = i128::from(self.vehicles.len() as u64) * vehicle_unit;

        let booth_qty: i128 = self
            .booths
            .iter()
            .filter_map(|b| parse_positive_int(&b.quantity))
            .map(i128::from)
            .sum();
        let booth_total = booth_qty * i128::from(self.prices.booth_space_fee_cents);

        let shirt_total: i128 = TShirtSize::ALL
            .iter()
            .enumerate()
            .map(|(i, size)| {
                let qty = parse_non_negative_int(&self.tshirt_qtys[i]).unwrap_or(0);
                let unit = self.prices.tshirt_prices.get(size).copied().unwrap_or(0);
                i128::from(qty) * i128::from(unit)
            })
            .sum();

        let owed_cents = vehicle_total + booth_total + shirt_total;
        let paid_cents = parse_dollars_to_cents(&self.fees_paid)
            .map(i128::from)
            .unwrap_or(0);
        let due_cents = owed_cents - paid_cents;

        self.owed_cents = owed_cents;
        self.due_cents = due_cents;
        self.owed_text = if owed_cents <= i128::from(i64::MAX) && owed_cents >= i128::from(i64::MIN)
        {
            format_usd(owed_cents as i64)
        } else {
            format_due_usd(owed_cents)
        };
        self.due_text = format_due_usd(due_cents);
        self.is_overpaid = due_cents < 0;
    }

    /// Returns `true` when any field differs semantically from the initial baseline.
    pub fn is_dirty(&self) -> bool {
        let phone_changed = match (
            normalize_optional_phone(Some(&self.phone)),
            normalize_optional_phone(Some(&self.baseline.phone_text)),
        ) {
            (Ok(cur), Ok(base)) => cur != base,
            _ => self.phone != self.baseline.phone_text,
        };
        let email_changed = self.email.trim() != self.baseline.email.trim();
        let paid_changed = match (
            parse_dollars_to_cents(&self.fees_paid),
            parse_dollars_to_cents(&self.baseline.fees_paid_text),
        ) {
            (Ok(cur), Ok(base)) => cur != base,
            _ => self.fees_paid != self.baseline.fees_paid_text,
        };

        if self.first_name != self.baseline.first_name
            || self.last_name != self.baseline.last_name
            || self.street_address != self.baseline.street_address
            || self.city != self.baseline.city
            || self.state_index != self.baseline.state_index
            || self.zip != self.baseline.zip
            || phone_changed
            || email_changed
            || self.is_club_member != self.baseline.is_club_member
            || paid_changed
        {
            return true;
        }

        if self.vehicles.len() != self.baseline.vehicles.len()
            || self
                .vehicles
                .iter()
                .zip(&self.baseline.vehicles)
                .any(|(v, snap)| {
                    v.id != snap.id
                        || v.car_number != snap.car_number
                        || v.year != snap.year
                        || v.make != snap.make
                        || v.model != snap.model
                        || v.is_featured != snap.is_featured
                })
        {
            return true;
        }

        if self.booths.len() != self.baseline.booths.len()
            || self
                .booths
                .iter()
                .zip(&self.baseline.booths)
                .any(|(b, (id, qty, company, desc))| {
                    b.id != *id
                        || b.quantity != *qty
                        || b.company_name != *company
                        || b.description != *desc
                })
        {
            return true;
        }

        self.tshirt_qtys
            .iter()
            .zip(&self.baseline.tshirt_qtys)
            .any(
                |(cur, base)| match (parse_non_negative_int(cur), parse_non_negative_int(base)) {
                    (Some(c), Some(b)) => c != b,
                    _ => cur != base,
                },
            )
    }

    /// Reverts all buffered fields and invalid flags back to the baseline snapshot.
    pub fn reset(&mut self) {
        self.first_name = self.baseline.first_name.clone();
        self.first_name_invalid = false;
        self.last_name = self.baseline.last_name.clone();
        self.last_name_invalid = false;
        self.street_address = self.baseline.street_address.clone();
        self.street_address_invalid = false;
        self.city = self.baseline.city.clone();
        self.city_invalid = false;
        self.state_index = self.baseline.state_index;
        self.zip = self.baseline.zip.clone();
        self.zip_invalid = false;
        self.phone = self.baseline.phone_text.clone();
        self.phone_invalid = false;
        self.email = self.baseline.email.clone();
        self.email_invalid = false;
        self.is_club_member = self.baseline.is_club_member;
        self.fees_paid = self.baseline.fees_paid_text.clone();
        self.fees_paid_invalid = false;

        self.vehicles = self
            .baseline
            .vehicles
            .iter()
            .map(|snap| VehicleFormRow {
                id: snap.id,
                car_number: snap.car_number,
                year: snap.year.clone(),
                year_invalid: false,
                make: snap.make.clone(),
                make_invalid: false,
                model: snap.model.clone(),
                model_invalid: false,
                is_featured: snap.is_featured,
            })
            .collect();

        self.booths = self
            .baseline
            .booths
            .iter()
            .map(|(id, qty, company, desc)| BoothFormRow {
                id: *id,
                quantity: qty.clone(),
                quantity_invalid: false,
                company_name: company.clone(),
                description: desc.clone(),
                description_invalid: false,
            })
            .collect();

        self.tshirt_qtys = self.baseline.tshirt_qtys.clone();
        self.tshirt_invalid = [false; 6];
        self.recalculate_fees();
    }

    /// Validates all fields, updates invalid highlight flags, and builds the save payload.
    pub fn validate_all(&mut self) -> Result<ValidatedPersonSave, Vec<String>> {
        let mut errors = Vec::new();

        self.first_name = capitalize_words(&self.first_name);
        self.last_name = capitalize_words(&self.last_name);
        self.street_address = capitalize_words(&self.street_address);
        self.city = capitalize_words(&self.city);
        for row in &mut self.vehicles {
            row.make = capitalize_words(&row.make);
            row.model = capitalize_words(&row.model);
        }
        for row in &mut self.booths {
            row.company_name = capitalize_words(&row.company_name);
        }

        self.first_name_invalid = self.first_name.trim().is_empty();
        if self.first_name_invalid {
            errors.push("First Name is required.".to_string());
        }

        self.last_name_invalid = self.last_name.trim().is_empty();
        if self.last_name_invalid {
            errors.push("Last Name is required.".to_string());
        }

        self.street_address_invalid = self.street_address.trim().is_empty();
        if self.street_address_invalid {
            errors.push("Street Address is required.".to_string());
        }

        self.city_invalid = self.city.trim().is_empty();
        if self.city_invalid {
            errors.push("City is required.".to_string());
        }

        let state_code = state_code_for_index(self.state_index).unwrap_or("FL");

        self.zip_invalid = !is_valid_zip(&self.zip);
        if self.zip_invalid {
            errors.push(
                "ZIP must be 5 digits or ZIP+4 (for example, 32801 or 32801-1234).".to_string(),
            );
        }

        let phone_blank = self.phone.trim().is_empty();
        let email_blank = self.email.trim().is_empty();

        let (phone_opt, email_opt) = if phone_blank && email_blank {
            self.phone_invalid = true;
            self.email_invalid = true;
            errors.push("At least one of Phone or Email must be provided.".to_string());
            (None, None)
        } else {
            let phone_val = if phone_blank {
                self.phone.clear();
                self.phone_invalid = false;
                None
            } else {
                match normalize_phone(&self.phone) {
                    Ok(digits) => {
                        self.phone_invalid = false;
                        self.phone = format_phone_dashes(&digits);
                        Some(digits)
                    }
                    Err(_) => {
                        self.phone_invalid = true;
                        errors.push(
                            "Phone must contain exactly 10 digits (for example, 555-123-4567)."
                                .to_string(),
                        );
                        None
                    }
                }
            };

            let email_val = if email_blank {
                self.email.clear();
                self.email_invalid = false;
                None
            } else if is_valid_email(&self.email) {
                self.email_invalid = false;
                Some(self.email.trim().to_string())
            } else {
                self.email_invalid = true;
                errors.push(
                    "Email must be a valid address (for example, name@example.com).".to_string(),
                );
                None
            };

            (phone_val, email_val)
        };

        let fees_paid_cents = match parse_dollars_to_cents(&self.fees_paid) {
            Ok(cents) => {
                self.fees_paid_invalid = false;
                self.fees_paid = format_cents(cents);
                Some(cents)
            }
            Err(_) => {
                self.fees_paid_invalid = true;
                errors.push(
                    "Amount Paid must be non-negative dollars and cents (for example, 25.00)."
                        .to_string(),
                );
                None
            }
        };

        let mut vehicle_syncs = Vec::with_capacity(self.vehicles.len());
        for (i, row) in self.vehicles.iter_mut().enumerate() {
            let num = i + 1;
            let year = parse_vehicle_year(&row.year);
            row.year_invalid = year.is_none();
            if row.year_invalid {
                errors.push(format!(
                    "Vehicle {num}: Year must be a 4-digit year (1000-9999)."
                ));
            }
            row.make_invalid = row.make.trim().is_empty();
            if row.make_invalid {
                errors.push(format!("Vehicle {num}: Make is required."));
            }
            row.model_invalid = row.model.trim().is_empty();
            if row.model_invalid {
                errors.push(format!("Vehicle {num}: Model is required."));
            }
            if let Some(year) = year
                && !row.make_invalid
                && !row.model_invalid
            {
                vehicle_syncs.push(VehicleSyncInput {
                    id: row.id,
                    input: VehicleInput {
                        year,
                        make: row.make.trim().to_string(),
                        model: row.model.trim().to_string(),
                        is_featured: row.is_featured,
                    },
                });
            }
        }

        let mut booth_syncs = Vec::with_capacity(self.booths.len());
        for (i, row) in self.booths.iter_mut().enumerate() {
            let num = i + 1;
            let qty = parse_positive_int(&row.quantity);
            row.quantity_invalid = qty.is_none();
            if row.quantity_invalid {
                errors.push(format!(
                    "Vendor Booth {num}: Quantity must be an integer of at least 1."
                ));
            }
            row.description_invalid = row.description.trim().is_empty();
            if row.description_invalid {
                errors.push(format!("Vendor Booth {num}: Description is required."));
            }
            if let Some(quantity) = qty
                && !row.description_invalid
            {
                booth_syncs.push(VendorBoothSyncInput {
                    id: row.id,
                    input: VendorBoothInput {
                        quantity,
                        company_name: normalize_optional_text(Some(row.company_name.as_str())),
                        description: row.description.trim().to_string(),
                    },
                });
            }
        }

        let mut tshirts = Vec::new();
        for (i, size) in TShirtSize::ALL.iter().enumerate() {
            match parse_non_negative_int(&self.tshirt_qtys[i]) {
                Some(qty) => {
                    self.tshirt_invalid[i] = false;
                    if qty == 0 {
                        self.tshirt_qtys[i].clear();
                    } else {
                        self.tshirt_qtys[i] = qty.to_string();
                        tshirts.push(TShirtOrderInput {
                            size: *size,
                            quantity: qty,
                        });
                    }
                }
                None => {
                    self.tshirt_invalid[i] = true;
                    errors.push(format!(
                        "T-Shirt ({size}): Quantity must be a non-negative integer."
                    ));
                }
            }
        }

        self.recalculate_fees();

        let no_items = self.vehicles.is_empty() && self.booths.is_empty() && tshirts.is_empty();
        if matches!(self.mode, PersonDialogMode::Add) && no_items {
            errors.push(
                "A person must have at least one vehicle, vendor booth, or t-shirt order."
                    .to_string(),
            );
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        if let PersonDialogMode::Edit { person_id } = self.mode
            && no_items
        {
            return Ok(ValidatedPersonSave::DeletePerson(person_id));
        }

        let person = PersonInput {
            first_name: self.first_name.trim().to_string(),
            last_name: self.last_name.trim().to_string(),
            street_address: self.street_address.trim().to_string(),
            city: self.city.trim().to_string(),
            state: state_code.to_string(),
            zip: self.zip.trim().to_string(),
            phone: phone_opt,
            email: email_opt,
            is_club_member: self.is_club_member,
        };
        let paid = fees_paid_cents.expect("validated fees paid");

        match self.mode {
            PersonDialogMode::Add => Ok(ValidatedPersonSave::Create {
                person,
                items: InitialItems {
                    vehicles: vehicle_syncs.into_iter().map(|v| v.input).collect(),
                    vendor_booths: booth_syncs.into_iter().map(|b| b.input).collect(),
                    tshirt_orders: tshirts,
                },
                fees_paid_cents: paid,
            }),
            PersonDialogMode::Edit { person_id } => Ok(ValidatedPersonSave::Update {
                person_id,
                person,
                fees_paid_cents: paid,
                vehicles: vehicle_syncs,
                booths: booth_syncs,
                tshirts,
            }),
        }
    }

    /// Formats a user-facing validation error message listing every invalid field.
    pub fn format_validation_error(errors: &[String]) -> String {
        let header = if errors.len() == 1 {
            "Please fix the following issue:"
        } else {
            "Please fix the following issues:"
        };
        let list = errors
            .iter()
            .map(|msg| format!("- {msg}"))
            .collect::<Vec<_>>()
            .join("\n");
        format!("{header}\n\n{list}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registration::{Person, TShirtOrder, Vehicle, VendorBooth};

    fn sample_prices() -> ShowPrices {
        let mut prices = ShowPrices {
            member_vehicle_fee_cents: 1500,
            non_member_vehicle_fee_cents: 2500,
            booth_space_fee_cents: 5000,
            ..ShowPrices::default()
        };
        prices.tshirt_prices.insert(TShirtSize::M, 2000);
        prices.tshirt_prices.insert(TShirtSize::XL, 2200);
        prices
    }

    #[test]
    fn state_list_is_alphabetical_has_51_entries_and_defaults_to_florida() {
        assert_eq!(US_STATES.len(), 51);
        assert_eq!(US_STATES[DEFAULT_STATE_INDEX], ("Florida", "FL"));
        for pair in US_STATES.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "states out of order: {:?} vs {:?}",
                pair[0],
                pair[1]
            );
        }
        assert_eq!(state_index_for_stored("fl"), Some(DEFAULT_STATE_INDEX));
        assert_eq!(state_index_for_stored("Florida"), Some(DEFAULT_STATE_INDEX));
        assert_eq!(state_index_for_stored("DC"), Some(8));
        assert_eq!(state_index_for_stored("XX"), None);

        assert_eq!(state_index_for_first_letter('A'), Some(0)); // Alabama
        assert_eq!(state_index_for_first_letter('a'), Some(0)); // Alabama
        assert_eq!(state_index_for_first_letter('V'), Some(45)); // Vermont
        assert_eq!(state_index_for_first_letter('v'), Some(45)); // Vermont
        assert_eq!(state_index_for_first_letter('W'), Some(47)); // Washington
        assert_eq!(state_index_for_first_letter('Z'), None);
        assert_eq!(state_index_for_first_letter('1'), None);
    }

    #[test]
    fn phone_email_and_zip_validators() {
        assert_eq!(
            normalize_phone_display("(305) 555-1234").expect("parens"),
            "305-555-1234"
        );
        assert_eq!(
            normalize_phone_display("3055551234").expect("plain"),
            "305-555-1234"
        );
        assert_eq!(
            normalize_phone_display(" 305.555 1234 ").expect("dots/spaces"),
            "305-555-1234"
        );
        assert!(normalize_phone_display("555-1234").is_err());
        assert!(normalize_phone_display("305-ABC-1234").is_err());

        assert!(is_valid_email("user@example.com"));
        assert!(is_valid_email("  a.b+c@sub.domain.org  "));
        assert!(!is_valid_email(""));
        assert!(!is_valid_email("user@localhost"));
        assert!(!is_valid_email("@example.com"));
        assert!(!is_valid_email("user@.com"));
        assert!(!is_valid_email("user@domain.123"));
        assert!(!is_valid_email("a b@example.com"));

        assert!(is_valid_zip("32801"));
        assert!(is_valid_zip("32801-1234"));
        assert!(!is_valid_zip("3280"));
        assert!(!is_valid_zip("328011234"));
        assert!(!is_valid_zip("32801-12"));
        assert!(!is_valid_zip("ABCDE"));
    }

    #[test]
    fn add_mode_defaults_live_fees_validation_and_reset() {
        let mut form = PersonFormState::new_add(sample_prices());
        assert_eq!(form.mode(), PersonDialogMode::Add);
        assert_eq!(form.state_index, DEFAULT_STATE_INDEX);
        assert_eq!(form.fees_paid, "0");
        assert_eq!(form.owed_text, "$0");
        assert_eq!(form.due_text, "$0");
        assert!(form.tshirt_qtys.iter().all(String::is_empty));
        assert!(!form.is_overpaid);
        assert!(!form.is_dirty());

        // Saving empty add form fails and flags required fields + combined contact error + zero items.
        let errs = form.validate_all().expect_err("empty form must fail");
        assert!(errs.len() >= 7);
        assert!(errs.iter().any(|e| e.contains("Phone or Email")));
        assert!(form.first_name_invalid);
        assert!(form.email_invalid);
        assert!(form.zip_invalid);
        assert!(form.phone_invalid);

        // Fill valid fields + vehicle + overpayment.
        form.set_text_field(PersonTextField::FirstName, "Jane".to_string());
        form.set_text_field(PersonTextField::LastName, "Doe".to_string());
        form.set_text_field(PersonTextField::StreetAddress, "100 Main St".to_string());
        form.set_text_field(PersonTextField::City, "Orlando".to_string());
        form.set_text_field(PersonTextField::Zip, "32801-1234".to_string());
        form.set_text_field(PersonTextField::Phone, "4075551234".to_string());
        form.blur_phone();
        assert_eq!(form.phone, "407-555-1234");
        form.set_text_field(PersonTextField::Email, "jane@example.com".to_string());
        form.add_vehicle();
        assert_eq!(form.vehicles[0].car_number_label(), "Pending");
        form.set_vehicle_field(0, VehicleField::Year, "1968".to_string());
        form.set_vehicle_field(0, VehicleField::Make, "Ford".to_string());
        form.set_vehicle_field(0, VehicleField::Model, "Mustang".to_string());
        assert_eq!(form.owed_text, "$25");
        assert_eq!(form.due_text, "$25");

        form.set_club_member(true);
        assert_eq!(form.owed_text, "$15");
        assert_eq!(form.due_text, "$15");

        form.set_text_field(PersonTextField::FeesPaid, "30".to_string());
        form.blur_fees_paid();
        assert_eq!(form.fees_paid, "30");
        assert_eq!(form.due_text, "($15)");
        assert!(form.is_overpaid);
        assert!(form.is_dirty());

        let saved = form.validate_all().expect("valid add form");
        match saved {
            ValidatedPersonSave::Create {
                person,
                items,
                fees_paid_cents,
            } => {
                assert_eq!(person.state, "FL");
                assert_eq!(person.phone.as_deref(), Some("4075551234"));
                assert_eq!(person.email.as_deref(), Some("jane@example.com"));
                assert_eq!(items.vehicles.len(), 1);
                assert_eq!(fees_paid_cents, 3000);
            }
            other => panic!("expected Create, got {other:?}"),
        }

        form.reset();
        assert!(!form.is_dirty());
        assert_eq!(form.first_name, "");
        assert_eq!(form.state_index, DEFAULT_STATE_INDEX);
        assert_eq!(form.owed_text, "$0");
        assert_eq!(form.due_text, "$0");
        assert!(!form.is_overpaid);
    }

    #[test]
    fn edit_mode_maps_state_and_detects_zero_item_delete() {
        let reg = PersonRegistration {
            person: Person {
                id: 7,
                first_name: "Grace".to_string(),
                last_name: "Hopper".to_string(),
                street_address: "1 Navy Way".to_string(),
                city: "Arlington".to_string(),
                state: "VA".to_string(),
                zip: "22202".to_string(),
                phone: Some("5551112222".to_string()),
                email: Some("grace@example.com".to_string()),
                is_club_member: true,
                fees_paid_cents: 5000,
            },
            vehicles: vec![Vehicle {
                id: 11,
                person_id: 7,
                car_number: 4,
                year: 1966,
                make: "Ford".to_string(),
                model: "GT40".to_string(),
                is_featured: true,
            }],
            vendor_booths: vec![VendorBooth {
                id: 21,
                person_id: 7,
                quantity: 1,
                company_name: None,
                description: "Books".to_string(),
            }],
            tshirt_orders: vec![TShirtOrder {
                person_id: 7,
                size: TShirtSize::M,
                quantity: 1,
            }],
            fees_due_cents: 8500,
            refund_due_cents: 0,
        };

        let mut form = PersonFormState::from_registration(&reg, sample_prices());
        assert_eq!(form.vehicles[0].car_number_label(), "#4");
        assert_eq!(form.phone, "555-111-2222");
        assert_eq!(state_code_for_index(form.state_index), Some("VA"));
        assert_eq!(form.owed_text, "$85");
        assert_eq!(form.due_text, "$35");
        assert!(!form.is_dirty());

        // Semantic equality: unformatted phone and equivalent paid text keep clean state.
        form.set_text_field(PersonTextField::Phone, "(555) 111 2222".to_string());
        form.set_text_field(PersonTextField::FeesPaid, "50".to_string());
        assert!(!form.is_dirty());

        // Remove all items -> validate_all returns DeletePerson(7).
        form.remove_vehicle(0);
        form.remove_booth(0);
        form.set_tshirt_qty(1, "0".to_string()); // M
        form.blur_tshirt_qty(1);
        assert_eq!(form.tshirt_qtys[1], "");
        assert!(form.is_dirty());
        assert_eq!(form.owed_text, "$0");
        assert_eq!(form.due_text, "($50)");
        assert!(form.is_overpaid);
        assert_eq!(
            form.validate_all().expect("delete confirmation"),
            ValidatedPersonSave::DeletePerson(7)
        );
    }

    #[test]
    fn optional_phone_or_email_requires_at_least_one() {
        let mut form = PersonFormState::new_add(sample_prices());
        form.set_text_field(PersonTextField::FirstName, "Alan".to_string());
        form.set_text_field(PersonTextField::LastName, "Turing".to_string());
        form.set_text_field(PersonTextField::StreetAddress, "1 Main".to_string());
        form.set_text_field(PersonTextField::City, "Orlando".to_string());
        form.set_text_field(PersonTextField::Zip, "32801".to_string());
        form.add_vehicle();
        form.set_vehicle_field(0, VehicleField::Year, "1969".to_string());
        form.set_vehicle_field(0, VehicleField::Make, "Chevy".to_string());
        form.set_vehicle_field(0, VehicleField::Model, "Camaro".to_string());

        // Neither phone nor email fails.
        let errs = form.validate_all().expect_err("both blank must fail");
        assert!(errs.iter().any(|e| e.contains("Phone or Email")));
        assert!(form.phone_invalid);
        assert!(form.email_invalid);

        // Phone only succeeds.
        form.set_text_field(PersonTextField::Phone, "3055550101".to_string());
        assert!(!form.phone_invalid);
        assert!(!form.email_invalid);
        let saved = form.validate_all().expect("phone only valid");
        match saved {
            ValidatedPersonSave::Create { person, .. } => {
                assert_eq!(person.phone.as_deref(), Some("3055550101"));
                assert_eq!(person.email, None);
            }
            other => panic!("expected Create, got {other:?}"),
        }

        // Clearing phone while setting email succeeds.
        form.set_text_field(PersonTextField::Email, "alan@example.com".to_string());
        form.set_text_field(PersonTextField::Phone, "   ".to_string());
        form.blur_phone();
        assert!(!form.phone_invalid);
        assert!(!form.email_invalid);
        let saved = form.validate_all().expect("email only valid");
        match saved {
            ValidatedPersonSave::Create { person, .. } => {
                assert_eq!(person.phone, None);
                assert_eq!(person.email.as_deref(), Some("alan@example.com"));
            }
            other => panic!("expected Create, got {other:?}"),
        }

        // Invalid non-empty phone still fails even when email is valid.
        form.set_text_field(PersonTextField::Phone, "123".to_string());
        assert!(form.phone_invalid);
        assert!(!form.email_invalid);
        assert!(form.validate_all().is_err());
    }

    #[test]
    fn capitalization_and_tshirt_blank_zero_normalization() {
        let mut form = PersonFormState::new_add(sample_prices());
        form.set_text_field(PersonTextField::FirstName, "mary jane".to_string());
        form.set_text_field(PersonTextField::LastName, "van der berg".to_string());
        form.set_text_field(
            PersonTextField::StreetAddress,
            "123 oak ridge rd".to_string(),
        );
        form.set_text_field(PersonTextField::City, "palm springs".to_string());
        form.blur_text_field(PersonTextField::FirstName);
        form.blur_text_field(PersonTextField::LastName);
        form.blur_text_field(PersonTextField::StreetAddress);
        form.blur_text_field(PersonTextField::City);
        assert_eq!(form.first_name, "Mary Jane");
        assert_eq!(form.last_name, "Van Der Berg");
        assert_eq!(form.street_address, "123 Oak Ridge Rd");
        assert_eq!(form.city, "Palm Springs");

        form.add_vehicle();
        form.set_vehicle_field(0, VehicleField::Make, "ford".to_string());
        form.set_vehicle_field(0, VehicleField::Model, "bel air".to_string());
        form.blur_vehicle_field(0, VehicleField::Make);
        form.blur_vehicle_field(0, VehicleField::Model);
        assert_eq!(form.vehicles[0].make, "Ford");
        assert_eq!(form.vehicles[0].model, "Bel Air");

        form.add_booth();
        form.set_booth_field(0, BoothField::CompanyName, "acme parts llc".to_string());
        form.blur_booth_field(0, BoothField::CompanyName);
        assert_eq!(form.booths[0].company_name, "Acme Parts Llc");

        // Entering "0" normalizes to blank on blur and is semantically clean vs blank.
        let mut tshirt_form = PersonFormState::new_add(sample_prices());
        tshirt_form.set_tshirt_qty(0, "0".to_string());
        assert!(!tshirt_form.is_dirty());
        tshirt_form.blur_tshirt_qty(0);
        assert_eq!(tshirt_form.tshirt_qtys[0], "");
        assert!(!tshirt_form.tshirt_invalid[0]);

        tshirt_form.set_tshirt_qty(1, "03".to_string());
        assert!(tshirt_form.is_dirty());
        tshirt_form.blur_tshirt_qty(1);
        assert_eq!(tshirt_form.tshirt_qtys[1], "3");
    }

    #[test]
    fn save_without_blur_capitalizes_fields() {
        let mut form = PersonFormState::new_add(sample_prices());
        form.set_text_field(PersonTextField::FirstName, "jean-luc".to_string());
        form.set_text_field(PersonTextField::LastName, "de la cruz".to_string());
        form.set_text_field(
            PersonTextField::StreetAddress,
            "123 oak-ridge rd".to_string(),
        );
        form.set_text_field(PersonTextField::City, "bel-air".to_string());
        form.set_text_field(PersonTextField::Zip, "32801".to_string());
        form.set_text_field(PersonTextField::Phone, "3055550199".to_string());

        form.add_vehicle();
        form.set_vehicle_field(0, VehicleField::Year, "1995".to_string());
        form.set_vehicle_field(0, VehicleField::Make, "ford".to_string());
        form.set_vehicle_field(0, VehicleField::Model, "f-150 lightning".to_string());

        form.add_booth();
        form.set_booth_field(0, BoothField::Quantity, "1".to_string());
        form.set_booth_field(0, BoothField::CompanyName, "acme auto-parts".to_string());
        form.set_booth_field(0, BoothField::Description, "parts".to_string());

        match form.validate_all().expect("valid save") {
            ValidatedPersonSave::Create { person, items, .. } => {
                assert_eq!(person.first_name, "Jean-Luc");
                assert_eq!(person.last_name, "De La Cruz");
                assert_eq!(person.street_address, "123 Oak-Ridge Rd");
                assert_eq!(person.city, "Bel-Air");
                assert_eq!(items.vehicles[0].make, "Ford");
                assert_eq!(items.vehicles[0].model, "F-150 Lightning");
                assert_eq!(
                    items.vendor_booths[0].company_name.as_deref(),
                    Some("Acme Auto-Parts")
                );
            }
            other => panic!("expected Create, got {other:?}"),
        }
    }
}
