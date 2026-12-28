//! Buffered Configuration form state and monetary parsing/formatting helpers.

use std::fmt;

use crate::registration::{ShowPrices, TShirtSize};

/// Identifies each editable monetary price field on the Configuration tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConfigField {
    MemberVehicle = 0,
    NonMemberVehicle = 1,
    BoothSpace = 2,
    TShirtS = 3,
    TShirtM = 4,
    TShirtL = 5,
    TShirtXl = 6,
    TShirtXxl = 7,
    TShirtXxxl = 8,
}

impl ConfigField {
    /// All nine Configuration price fields in display order.
    pub const ALL: [Self; 9] = [
        Self::MemberVehicle,
        Self::NonMemberVehicle,
        Self::BoothSpace,
        Self::TShirtS,
        Self::TShirtM,
        Self::TShirtL,
        Self::TShirtXl,
        Self::TShirtXxl,
        Self::TShirtXxxl,
    ];

    /// Converts a Slint field index (`0..=8`) to a `ConfigField`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::MemberVehicle),
            1 => Some(Self::NonMemberVehicle),
            2 => Some(Self::BoothSpace),
            3 => Some(Self::TShirtS),
            4 => Some(Self::TShirtM),
            5 => Some(Self::TShirtL),
            6 => Some(Self::TShirtXl),
            7 => Some(Self::TShirtXxl),
            8 => Some(Self::TShirtXxxl),
            _ => None,
        }
    }

    /// Returns the zero-based field index used by Slint callbacks.
    pub const fn index(self) -> i32 {
        self as i32
    }

    /// Returns the user-facing field label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::MemberVehicle => "Member Vehicle Fee",
            Self::NonMemberVehicle => "Non-Member Vehicle Fee",
            Self::BoothSpace => "Vendor Booth Space Fee",
            Self::TShirtS => "T-Shirt Price (S)",
            Self::TShirtM => "T-Shirt Price (M)",
            Self::TShirtL => "T-Shirt Price (L)",
            Self::TShirtXl => "T-Shirt Price (XL)",
            Self::TShirtXxl => "T-Shirt Price (XXL)",
            Self::TShirtXxxl => "T-Shirt Price (XXXL)",
        }
    }

    fn size(self) -> Option<TShirtSize> {
        match self {
            Self::TShirtS => Some(TShirtSize::S),
            Self::TShirtM => Some(TShirtSize::M),
            Self::TShirtL => Some(TShirtSize::L),
            Self::TShirtXl => Some(TShirtSize::XL),
            Self::TShirtXxl => Some(TShirtSize::XXL),
            Self::TShirtXxxl => Some(TShirtSize::XXXL),
            Self::MemberVehicle | Self::NonMemberVehicle | Self::BoothSpace => None,
        }
    }
}

/// Error returned when a monetary field string cannot be parsed to non-negative cents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PriceParseError {
    Empty,
    InvalidFormat,
    Overflow,
}

impl fmt::Display for PriceParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "Value cannot be empty."),
            Self::InvalidFormat => write!(
                f,
                "Expected non-negative dollars and cents with up to 2 decimal places (for example, 25.00)."
            ),
            Self::Overflow => write!(f, "Value is too large."),
        }
    }
}

impl std::error::Error for PriceParseError {}

/// Formats a non-negative integer cent amount with exactly two decimal places.
pub fn format_cents(cents: i64) -> String {
    let dollars = cents / 100;
    let remainder = (cents % 100).abs();
    if cents < 0 {
        format!("-{}.{:02}", dollars.abs(), remainder)
    } else {
        format!("{dollars}.{remainder:02}")
    }
}

fn parse_cents_part(frac_str: &str) -> Result<i64, PriceParseError> {
    if frac_str.len() > 2 || !frac_str.bytes().all(|b| b.is_ascii_digit()) {
        return Err(PriceParseError::InvalidFormat);
    }
    let bytes = frac_str.as_bytes();
    let value = match bytes {
        [] => 0,
        [d1] => (d1 - b'0') as i64 * 10,
        [d1, d2] => (d1 - b'0') as i64 * 10 + (d2 - b'0') as i64,
        _ => return Err(PriceParseError::InvalidFormat),
    };
    Ok(value)
}

/// Parses a non-negative dollars-and-cents string into integer cents.
///
/// Accepts forms such as `"0"`, `"25"`, `"25."`, `"25.5"`, `"25.50"`, `".5"`, and `".50"`
/// after trimming leading/trailing whitespace. Rejects empty strings, signs (`+`/`-`),
/// currency symbols, commas, letters, multiple decimal points, more than 2 decimal digits,
/// a lone `"."`, and `i64` overflow.
pub fn parse_dollars_to_cents(raw: &str) -> Result<i64, PriceParseError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(PriceParseError::Empty);
    }

    let (whole_str, frac_str) = match trimmed.split_once('.') {
        Some((w, f)) if !f.contains('.') => (w, f),
        Some(_) => return Err(PriceParseError::InvalidFormat),
        None => (trimmed, ""),
    };

    if whole_str.is_empty() && frac_str.is_empty() {
        return Err(PriceParseError::InvalidFormat);
    }
    if !whole_str.bytes().all(|b| b.is_ascii_digit()) {
        return Err(PriceParseError::InvalidFormat);
    }

    let dollars: i64 = if whole_str.is_empty() {
        0
    } else {
        whole_str.parse().map_err(|_| PriceParseError::Overflow)?
    };
    let cents_part = parse_cents_part(frac_str)?;

    dollars
        .checked_mul(100)
        .and_then(|d| d.checked_add(cents_part))
        .ok_or(PriceParseError::Overflow)
}

fn price_from_show_prices(prices: &ShowPrices, field: ConfigField) -> i64 {
    match field {
        ConfigField::MemberVehicle => prices.member_vehicle_fee_cents,
        ConfigField::NonMemberVehicle => prices.non_member_vehicle_fee_cents,
        ConfigField::BoothSpace => prices.booth_space_fee_cents,
        other => {
            let size = other.size().expect("t-shirt field must map to size");
            prices.tshirt_prices.get(&size).copied().unwrap_or(0)
        }
    }
}

fn set_price_on_show_prices(prices: &mut ShowPrices, field: ConfigField, cents: i64) {
    match field {
        ConfigField::MemberVehicle => prices.member_vehicle_fee_cents = cents,
        ConfigField::NonMemberVehicle => prices.non_member_vehicle_fee_cents = cents,
        ConfigField::BoothSpace => prices.booth_space_fee_cents = cents,
        other => {
            let size = other.size().expect("t-shirt field must map to size");
            prices.tshirt_prices.insert(size, cents);
        }
    }
}

/// Buffered state for the Configuration tab form.
#[derive(Debug, Clone)]
pub struct ConfigFormState {
    baseline: ShowPrices,
    next_car_number: i64,
    texts: [String; 9],
    invalid: [bool; 9],
}

impl Default for ConfigFormState {
    fn default() -> Self {
        Self::from_db(ShowPrices::default(), 1)
    }
}

impl ConfigFormState {
    /// Initializes form state from database values formatted to 2 decimal places.
    pub fn from_db(prices: ShowPrices, next_car_number: i64) -> Self {
        let texts = std::array::from_fn(|i| {
            let field = ConfigField::from_index(i as i32).expect("0..9 index");
            format_cents(price_from_show_prices(&prices, field))
        });
        Self {
            baseline: prices,
            next_car_number,
            texts,
            invalid: [false; 9],
        }
    }

    /// Returns the buffered text for `field`.
    pub fn text(&self, field: ConfigField) -> &str {
        &self.texts[field.index() as usize]
    }

    /// Returns whether `field` currently holds an invalid value.
    pub fn is_invalid(&self, field: ConfigField) -> bool {
        self.invalid[field.index() as usize]
    }

    /// Returns the read-only next car number.
    pub fn next_car_number(&self) -> i64 {
        self.next_car_number
    }

    /// Updates the cached read-only next car number after vehicle registrations change.
    pub fn set_next_car_number(&mut self, next_car_number: i64) {
        self.next_car_number = next_car_number;
    }

    /// Updates a buffered field value and refreshes its invalid flag.
    pub fn set_field(&mut self, field: ConfigField, text: String) {
        let idx = field.index() as usize;
        self.invalid[idx] = parse_dollars_to_cents(&text).is_err();
        self.texts[idx] = text;
    }

    /// Normalizes `field` to exactly two decimal places if its current value is valid.
    pub fn normalize_field_on_blur(&mut self, field: ConfigField) {
        let idx = field.index() as usize;
        if let Ok(cents) = parse_dollars_to_cents(&self.texts[idx]) {
            self.texts[idx] = format_cents(cents);
            self.invalid[idx] = false;
        } else {
            self.invalid[idx] = true;
        }
    }

    /// Returns `true` when any field is invalid or differs in cents from the database baseline.
    pub fn is_dirty(&self) -> bool {
        for field in ConfigField::ALL {
            let idx = field.index() as usize;
            if self.invalid[idx] {
                return true;
            }
            match parse_dollars_to_cents(&self.texts[idx]) {
                Ok(cents) => {
                    if cents != price_from_show_prices(&self.baseline, field) {
                        return true;
                    }
                }
                Err(_) => return true,
            }
        }
        false
    }

    /// Validates all nine fields, returning parsed `ShowPrices` or invalid field labels.
    pub fn validate_all(&self) -> Result<ShowPrices, Vec<&'static str>> {
        let mut prices = ShowPrices::default();
        let mut invalid_fields = Vec::new();
        for field in ConfigField::ALL {
            let idx = field.index() as usize;
            match parse_dollars_to_cents(&self.texts[idx]) {
                Ok(cents) => set_price_on_show_prices(&mut prices, field, cents),
                Err(_) => invalid_fields.push(field.label()),
            }
        }
        if invalid_fields.is_empty() {
            Ok(prices)
        } else {
            Err(invalid_fields)
        }
    }

    /// Reverts all buffered values and invalid flags back to the baseline database values.
    pub fn reset(&mut self) {
        for field in ConfigField::ALL {
            let idx = field.index() as usize;
            self.texts[idx] = format_cents(price_from_show_prices(&self.baseline, field));
            self.invalid[idx] = false;
        }
    }

    /// Replaces the baseline with `saved`, normalizes all displayed fields, and clears errors.
    pub fn commit_saved(&mut self, saved: ShowPrices) {
        self.baseline = saved;
        self.reset();
    }

    /// Formats a user-facing validation error message naming each invalid field and expected format.
    pub fn format_validation_error(invalid_fields: &[&str]) -> String {
        let header = if invalid_fields.len() == 1 {
            "The following field has an invalid value:"
        } else {
            "The following fields have invalid values:"
        };
        let list = invalid_fields
            .iter()
            .map(|name| format!("- {name}"))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "{header}\n\n{list}\n\nExpected format: non-negative dollars and cents with up to 2 decimal places (for example, 25.00)."
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_formats() {
        assert_eq!(parse_dollars_to_cents("0"), Ok(0));
        assert_eq!(parse_dollars_to_cents("0.00"), Ok(0));
        assert_eq!(parse_dollars_to_cents("25"), Ok(2500));
        assert_eq!(parse_dollars_to_cents("25."), Ok(2500));
        assert_eq!(parse_dollars_to_cents("25.5"), Ok(2550));
        assert_eq!(parse_dollars_to_cents("25.50"), Ok(2550));
        assert_eq!(parse_dollars_to_cents(".5"), Ok(50));
        assert_eq!(parse_dollars_to_cents(".05"), Ok(5));
        assert_eq!(parse_dollars_to_cents("  12.3  "), Ok(1230));
    }

    #[test]
    fn parse_invalid_formats() {
        for bad in [
            "",
            "   ",
            ".",
            "-1",
            "-0.01",
            "+5.00",
            "$5.00",
            "1,000.00",
            "12.345",
            "1.2.3",
            "abc",
            "99999999999999999999.00",
        ] {
            assert!(
                parse_dollars_to_cents(bad).is_err(),
                "expected '{bad}' to be rejected"
            );
        }
    }

    #[test]
    fn dirty_state_tracks_semantic_equality_and_invalid_values() {
        let prices = ShowPrices {
            member_vehicle_fee_cents: 2500,
            ..ShowPrices::default()
        };
        let mut form = ConfigFormState::from_db(prices, 3);
        assert!(!form.is_dirty());

        // Equivalent shorthand representation is clean.
        form.set_field(ConfigField::MemberVehicle, "25".to_string());
        assert!(!form.is_dirty());

        // Different value marks form dirty.
        form.set_field(ConfigField::MemberVehicle, "30.00".to_string());
        assert!(form.is_dirty());

        // Manual revert back to stored value clears dirty state.
        form.set_field(ConfigField::MemberVehicle, "25.00".to_string());
        assert!(!form.is_dirty());

        // Invalid value marks form dirty and invalid.
        form.set_field(ConfigField::MemberVehicle, "bad".to_string());
        assert!(form.is_dirty());
        assert!(form.is_invalid(ConfigField::MemberVehicle));

        // Reset restores baseline and clears invalid flag.
        form.reset();
        assert!(!form.is_dirty());
        assert!(!form.is_invalid(ConfigField::MemberVehicle));
        assert_eq!(form.text(ConfigField::MemberVehicle), "25.00");
    }

    #[test]
    fn validation_error_names_all_invalid_fields_and_format() {
        let msg =
            ConfigFormState::format_validation_error(&["Member Vehicle Fee", "T-Shirt Price (M)"]);
        assert!(msg.contains("Member Vehicle Fee"));
        assert!(msg.contains("T-Shirt Price (M)"));
        assert!(msg.contains("2 decimal places"));
    }

    #[test]
    fn blur_normalizes_valid_value_and_keeps_invalid() {
        let mut form = ConfigFormState::default();
        form.set_field(ConfigField::BoothSpace, "40.5".to_string());
        form.normalize_field_on_blur(ConfigField::BoothSpace);
        assert_eq!(form.text(ConfigField::BoothSpace), "40.50");
        assert!(!form.is_invalid(ConfigField::BoothSpace));

        form.set_field(ConfigField::BoothSpace, "oops".to_string());
        form.normalize_field_on_blur(ConfigField::BoothSpace);
        assert_eq!(form.text(ConfigField::BoothSpace), "oops");
        assert!(form.is_invalid(ConfigField::BoothSpace));
    }
}
