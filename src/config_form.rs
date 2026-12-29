//! Buffered Configuration form state and monetary parsing/formatting helpers.

use std::fmt;

use crate::date_util::{
    CalendarDate, days_in_month, month_name, next_month, prev_month, today_utc, weekday_sunday_zero,
};
use crate::registration::{ShowConfig, ShowInfo, ShowPrices, TShirtSize, normalize_optional_text};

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

/// Formats an integer cent amount as whole dollars when cents are zero (e.g., `"12"`)
/// or with two decimal places when cents are non-zero (e.g., `"12.34"`).
pub fn format_cents(cents: i64) -> String {
    let abs = i128::from(cents).unsigned_abs();
    let dollars = abs / 100;
    let remainder = abs % 100;
    if cents < 0 {
        if remainder == 0 {
            format!("-{dollars}")
        } else {
            format!("-{dollars}.{remainder:02}")
        }
    } else if remainder == 0 {
        format!("{dollars}")
    } else {
        format!("{dollars}.{remainder:02}")
    }
}

/// Capitalizes the first character of each word separated by whitespace or a hyphen while
/// preserving existing uppercase letters inside words (for example, `"123 main st"` ->
/// `"123 Main St"`, `"bel-air"` -> `"Bel-Air"`, `"GT40"` -> `"GT40"`).
pub fn capitalize_words(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut at_word_start = true;
    for ch in input.chars() {
        if ch.is_whitespace() || ch == '-' {
            result.push(ch);
            at_word_start = true;
        } else if at_word_start {
            for upper in ch.to_uppercase() {
                result.push(upper);
            }
            at_word_start = false;
        } else {
            result.push(ch);
        }
    }
    result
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

/// Target date field for the in-window calendar date picker popup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatePickerTarget {
    StartDate,
    EndDate,
}

/// One day cell inside the 6x7 Sunday-Saturday calendar grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePickerDayCell {
    pub label: String,
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub in_month: bool,
    pub is_selected: bool,
}

/// Transient state for the in-window calendar date picker popup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePickerState {
    pub target: DatePickerTarget,
    pub view_year: i32,
    pub view_month: u8,
    pub selected: Option<CalendarDate>,
}

impl DatePickerState {
    /// Opens a date picker anchored at `current_date`, else `fallback_date`, else today (UTC).
    pub fn open(
        target: DatePickerTarget,
        current_date: Option<CalendarDate>,
        fallback_date: Option<CalendarDate>,
    ) -> Self {
        let anchor = current_date.or(fallback_date).unwrap_or_else(today_utc);
        Self {
            target,
            view_year: anchor.year,
            view_month: anchor.month,
            selected: current_date,
        }
    }

    /// Navigates the calendar view one month backward (clamped at year 1000).
    pub fn prev_month(&mut self) {
        let (y, m) = prev_month(self.view_year, self.view_month);
        self.view_year = y;
        self.view_month = m;
    }

    /// Navigates the calendar view one month forward (clamped at year 9999).
    pub fn next_month(&mut self) {
        let (y, m) = next_month(self.view_year, self.view_month);
        self.view_year = y;
        self.view_month = m;
    }

    /// Returns the dialog title for the target date field.
    pub const fn title(&self) -> &'static str {
        match self.target {
            DatePickerTarget::StartDate => "Select Start Date",
            DatePickerTarget::EndDate => "Select End Date",
        }
    }

    /// Returns the visible month and year label (for example, `"June 2026"`).
    pub fn month_year_label(&self) -> String {
        format!("{} {}", month_name(self.view_month), self.view_year)
    }

    /// Builds 42 calendar cells (6 rows x 7 columns, Sunday through Saturday).
    pub fn cells(&self) -> Vec<DatePickerDayCell> {
        let first_weekday = weekday_sunday_zero(self.view_year, self.view_month, 1) as usize;
        let current_days = days_in_month(self.view_year, self.view_month);
        let (py, pm) = prev_month(self.view_year, self.view_month);
        let prev_days = days_in_month(py, pm);
        let (ny, nm) = next_month(self.view_year, self.view_month);

        let mut cells = Vec::with_capacity(42);
        for slot in 0..42usize {
            let (year, month, day, in_month) = if slot < first_weekday {
                let offset = (first_weekday - slot) as u8;
                let d = prev_days - offset + 1;
                (py, pm, d, false)
            } else if slot < first_weekday + current_days as usize {
                let d = (slot - first_weekday + 1) as u8;
                (self.view_year, self.view_month, d, true)
            } else {
                let d = (slot - first_weekday - current_days as usize + 1) as u8;
                (ny, nm, d, false)
            };
            let is_selected = self
                .selected
                .is_some_and(|sel| sel.year == year && sel.month == month && sel.day == day);
            cells.push(DatePickerDayCell {
                label: day.to_string(),
                year,
                month,
                day,
                in_month,
                is_selected,
            });
        }
        cells
    }
}

/// Buffered state for the Configuration tab form.
#[derive(Debug, Clone)]
pub struct ConfigFormState {
    baseline: ShowConfig,
    next_car_number: i64,
    show_name: String,
    start_date: String,
    start_date_invalid: bool,
    end_date: String,
    end_date_invalid: bool,
    texts: [String; 9],
    invalid: [bool; 9],
}

impl Default for ConfigFormState {
    fn default() -> Self {
        Self::from_db(ShowConfig::default(), 1)
    }
}

fn format_iso_for_display(iso: Option<&str>) -> String {
    iso.and_then(CalendarDate::parse_iso)
        .map(CalendarDate::format_us)
        .unwrap_or_default()
}

impl ConfigFormState {
    /// Initializes form state from database values with US dates and whole-dollar/cents prices.
    pub fn from_db(config: ShowConfig, next_car_number: i64) -> Self {
        let show_name = config.info.show_name.clone().unwrap_or_default();
        let start_date = format_iso_for_display(config.info.start_date.as_deref());
        let end_date = format_iso_for_display(config.info.end_date.as_deref());
        let texts = std::array::from_fn(|i| {
            let field = ConfigField::from_index(i as i32).expect("0..9 index");
            format_cents(price_from_show_prices(&config.prices, field))
        });
        Self {
            baseline: config,
            next_car_number,
            show_name,
            start_date,
            start_date_invalid: false,
            end_date,
            end_date_invalid: false,
            texts,
            invalid: [false; 9],
        }
    }

    /// Returns the buffered show name text.
    pub fn show_name(&self) -> &str {
        &self.show_name
    }

    /// Returns the buffered start date text (`MM/DD/YYYY` when normalized).
    pub fn start_date(&self) -> &str {
        &self.start_date
    }

    /// Returns the buffered end date text (`MM/DD/YYYY` when normalized).
    pub fn end_date(&self) -> &str {
        &self.end_date
    }

    /// Returns whether the start date field is currently invalid.
    pub fn is_start_date_invalid(&self) -> bool {
        self.start_date_invalid
    }

    /// Returns whether the end date field is currently invalid.
    pub fn is_end_date_invalid(&self) -> bool {
        self.end_date_invalid
    }

    /// Parses the current buffered start date as a `CalendarDate` if valid.
    pub fn parsed_start_date(&self) -> Option<CalendarDate> {
        CalendarDate::parse_us(&self.start_date)
    }

    /// Parses the current buffered end date as a `CalendarDate` if valid.
    pub fn parsed_end_date(&self) -> Option<CalendarDate> {
        CalendarDate::parse_us(&self.end_date)
    }

    /// Updates the buffered show name.
    pub fn set_show_name(&mut self, value: String) {
        self.show_name = value;
    }

    /// Capitalizes the first letter of each word in the show name on blur.
    pub fn blur_show_name(&mut self) {
        self.show_name = capitalize_words(&self.show_name);
    }

    /// Updates the buffered start date and refreshes date validity flags.
    pub fn set_start_date(&mut self, value: String) {
        self.start_date = value;
        self.refresh_date_validity();
    }

    /// Updates the buffered end date and refreshes date validity flags.
    pub fn set_end_date(&mut self, value: String) {
        self.end_date = value;
        self.refresh_date_validity();
    }

    /// Normalizes the start date to `MM/DD/YYYY` on blur when valid.
    pub fn blur_start_date(&mut self) {
        if let Some(date) = CalendarDate::parse_us(&self.start_date) {
            self.start_date = date.format_us();
        } else if self.start_date.trim().is_empty() {
            self.start_date.clear();
        }
        self.refresh_date_validity();
    }

    /// Normalizes the end date to `MM/DD/YYYY` on blur when valid.
    pub fn blur_end_date(&mut self) {
        if let Some(date) = CalendarDate::parse_us(&self.end_date) {
            self.end_date = date.format_us();
        } else if self.end_date.trim().is_empty() {
            self.end_date.clear();
        }
        self.refresh_date_validity();
    }

    /// Sets the start date from a calendar selection and refreshes validity flags.
    pub fn pick_start_date(&mut self, date: CalendarDate) {
        self.start_date = date.format_us();
        self.refresh_date_validity();
    }

    /// Sets the end date from a calendar selection and refreshes validity flags.
    pub fn pick_end_date(&mut self, date: CalendarDate) {
        self.end_date = date.format_us();
        self.refresh_date_validity();
    }

    /// Clears the start date field and refreshes validity flags.
    pub fn clear_start_date(&mut self) {
        self.start_date.clear();
        self.refresh_date_validity();
    }

    /// Clears the end date field and refreshes validity flags.
    pub fn clear_end_date(&mut self) {
        self.end_date.clear();
        self.refresh_date_validity();
    }

    fn refresh_date_validity(&mut self) {
        let start_empty = self.start_date.trim().is_empty();
        let end_empty = self.end_date.trim().is_empty();
        match (start_empty, end_empty) {
            (true, true) => {
                self.start_date_invalid = false;
                self.end_date_invalid = false;
            }
            (false, true) => {
                self.start_date_invalid = CalendarDate::parse_us(&self.start_date).is_none();
                self.end_date_invalid = true;
            }
            (true, false) => {
                self.start_date_invalid = true;
                self.end_date_invalid = CalendarDate::parse_us(&self.end_date).is_none();
            }
            (false, false) => {
                let start = CalendarDate::parse_us(&self.start_date);
                let end = CalendarDate::parse_us(&self.end_date);
                match (start, end) {
                    (Some(s), Some(e)) => {
                        self.start_date_invalid = false;
                        self.end_date_invalid = e < s;
                    }
                    (s, e) => {
                        self.start_date_invalid = s.is_none();
                        self.end_date_invalid = e.is_none();
                    }
                }
            }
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

    /// Normalizes `field` to whole dollars (or two decimal places for non-zero cents) if valid.
    pub fn normalize_field_on_blur(&mut self, field: ConfigField) {
        let idx = field.index() as usize;
        if let Ok(cents) = parse_dollars_to_cents(&self.texts[idx]) {
            self.texts[idx] = format_cents(cents);
            self.invalid[idx] = false;
        } else {
            self.invalid[idx] = true;
        }
    }

    /// Returns `true` when any field is invalid or differs semantically from the database baseline.
    pub fn is_dirty(&self) -> bool {
        if normalize_optional_text(Some(&self.show_name)) != self.baseline.info.show_name {
            return true;
        }
        if self.start_date_invalid || self.end_date_invalid {
            return true;
        }
        let start_iso = if self.start_date.trim().is_empty() {
            None
        } else {
            match CalendarDate::parse_us(&self.start_date) {
                Some(d) => Some(d.format_iso()),
                None => return true,
            }
        };
        let end_iso = if self.end_date.trim().is_empty() {
            None
        } else {
            match CalendarDate::parse_us(&self.end_date) {
                Some(d) => Some(d.format_iso()),
                None => return true,
            }
        };
        if start_iso != self.baseline.info.start_date || end_iso != self.baseline.info.end_date {
            return true;
        }
        for field in ConfigField::ALL {
            let idx = field.index() as usize;
            if self.invalid[idx] {
                return true;
            }
            match parse_dollars_to_cents(&self.texts[idx]) {
                Ok(cents) => {
                    if cents != price_from_show_prices(&self.baseline.prices, field) {
                        return true;
                    }
                }
                Err(_) => return true,
            }
        }
        false
    }

    /// Validates show details and all nine price fields, returning `ShowConfig` or error lines.
    pub fn validate_all(&mut self) -> Result<ShowConfig, Vec<String>> {
        let mut errors = Vec::new();
        let show_name = normalize_optional_text(Some(&self.show_name));

        let start_empty = self.start_date.trim().is_empty();
        let end_empty = self.end_date.trim().is_empty();
        let (start_date, end_date) = match (start_empty, end_empty) {
            (true, true) => {
                self.start_date_invalid = false;
                self.end_date_invalid = false;
                (None, None)
            }
            (false, true) => {
                let start = CalendarDate::parse_us(&self.start_date);
                self.start_date_invalid = start.is_none();
                self.end_date_invalid = true;
                if start.is_none() {
                    errors
                        .push("Start Date must be a valid date in MM/DD/YYYY format.".to_string());
                }
                errors.push("End Date is required when Start Date is set.".to_string());
                (None, None)
            }
            (true, false) => {
                let end = CalendarDate::parse_us(&self.end_date);
                self.start_date_invalid = true;
                self.end_date_invalid = end.is_none();
                errors.push("Start Date is required when End Date is set.".to_string());
                if end.is_none() {
                    errors.push("End Date must be a valid date in MM/DD/YYYY format.".to_string());
                }
                (None, None)
            }
            (false, false) => {
                let start = CalendarDate::parse_us(&self.start_date);
                let end = CalendarDate::parse_us(&self.end_date);
                match (start, end) {
                    (Some(s), Some(e)) => {
                        self.start_date = s.format_us();
                        self.end_date = e.format_us();
                        self.start_date_invalid = false;
                        if e < s {
                            self.end_date_invalid = true;
                            errors.push("End Date must be on or after Start Date.".to_string());
                            (None, None)
                        } else {
                            self.end_date_invalid = false;
                            (Some(s.format_iso()), Some(e.format_iso()))
                        }
                    }
                    (s, e) => {
                        self.start_date_invalid = s.is_none();
                        self.end_date_invalid = e.is_none();
                        if s.is_none() {
                            errors.push(
                                "Start Date must be a valid date in MM/DD/YYYY format.".to_string(),
                            );
                        }
                        if e.is_none() {
                            errors.push(
                                "End Date must be a valid date in MM/DD/YYYY format.".to_string(),
                            );
                        }
                        (None, None)
                    }
                }
            }
        };

        let mut prices = ShowPrices::default();
        for field in ConfigField::ALL {
            let idx = field.index() as usize;
            match parse_dollars_to_cents(&self.texts[idx]) {
                Ok(cents) => {
                    self.invalid[idx] = false;
                    set_price_on_show_prices(&mut prices, field, cents);
                }
                Err(_) => {
                    self.invalid[idx] = true;
                    errors.push(format!(
                        "{}: expected non-negative dollars and cents with up to 2 decimal places (for example, 25.00).",
                        field.label()
                    ));
                }
            }
        }

        if errors.is_empty() {
            Ok(ShowConfig {
                info: ShowInfo {
                    show_name,
                    start_date,
                    end_date,
                },
                prices,
            })
        } else {
            Err(errors)
        }
    }

    /// Reverts all buffered values and invalid flags back to the baseline database values.
    pub fn reset(&mut self) {
        self.show_name = self.baseline.info.show_name.clone().unwrap_or_default();
        self.start_date = format_iso_for_display(self.baseline.info.start_date.as_deref());
        self.start_date_invalid = false;
        self.end_date = format_iso_for_display(self.baseline.info.end_date.as_deref());
        self.end_date_invalid = false;
        for field in ConfigField::ALL {
            let idx = field.index() as usize;
            self.texts[idx] = format_cents(price_from_show_prices(&self.baseline.prices, field));
            self.invalid[idx] = false;
        }
    }

    /// Replaces the baseline with `saved`, normalizes all displayed fields, and clears errors.
    pub fn commit_saved(&mut self, saved: ShowConfig) {
        self.baseline = saved;
        self.reset();
    }

    /// Formats a user-facing validation error message naming each invalid field.
    pub fn format_validation_error(errors: &[String]) -> String {
        let header = if errors.len() == 1 {
            "The following field has an invalid value:"
        } else {
            "The following fields have invalid values:"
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
        let mut form = ConfigFormState::from_db(
            ShowConfig {
                info: ShowInfo::default(),
                prices,
            },
            3,
        );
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
        assert_eq!(form.text(ConfigField::MemberVehicle), "25");
    }

    #[test]
    fn validation_error_names_all_invalid_fields_and_format() {
        let msg = ConfigFormState::format_validation_error(&[
            "Member Vehicle Fee: expected non-negative dollars and cents with up to 2 decimal places (for example, 25.00).".to_string(),
            "End Date must be on or after Start Date.".to_string(),
        ]);
        assert!(msg.contains("Member Vehicle Fee"));
        assert!(msg.contains("End Date"));
        assert!(msg.contains("2 decimal places"));
    }

    #[test]
    fn show_details_date_validation_and_picker_grid() {
        let cfg = ShowConfig {
            info: ShowInfo {
                show_name: Some("Fall Cruise".to_string()),
                start_date: Some("2026-10-03".to_string()),
                end_date: Some("2026-10-04".to_string()),
            },
            prices: ShowPrices::default(),
        };
        let mut form = ConfigFormState::from_db(cfg, 2);
        assert_eq!(form.show_name(), "Fall Cruise");
        assert_eq!(form.start_date(), "10/03/2026");
        assert_eq!(form.end_date(), "10/04/2026");
        assert!(!form.is_dirty());

        // Equivalent unpadded US date is clean and normalizes on blur.
        form.set_start_date("10/3/2026".to_string());
        assert!(!form.is_dirty());
        form.blur_start_date();
        assert_eq!(form.start_date(), "10/03/2026");

        // Single-day show (end == start) is valid.
        form.set_end_date("10/03/2026".to_string());
        assert!(form.is_dirty());
        assert!(!form.is_end_date_invalid());
        assert!(form.validate_all().is_ok());

        // End before start is invalid.
        form.set_end_date("10/02/2026".to_string());
        assert!(form.is_end_date_invalid());
        let errs = form.validate_all().expect_err("end < start");
        assert!(errs.iter().any(|e| e.contains("on or after Start Date")));

        // Clearing only one date is invalid.
        form.clear_end_date();
        assert!(form.is_end_date_invalid());
        assert!(form.validate_all().is_err());

        // Clearing both dates is valid.
        form.clear_start_date();
        assert!(!form.is_start_date_invalid());
        assert!(!form.is_end_date_invalid());
        let saved = form.validate_all().expect("both cleared");
        assert_eq!(saved.info.start_date, None);
        assert_eq!(saved.info.end_date, None);

        // Date picker grid produces 42 cells starting on Sunday.
        let mut picker = DatePickerState::open(
            DatePickerTarget::StartDate,
            CalendarDate::new(2026, 6, 15),
            None,
        );
        assert_eq!(picker.month_year_label(), "June 2026");
        let cells = picker.cells();
        assert_eq!(cells.len(), 42);
        // June 1, 2026 is Monday -> slot 0 is May 31, slot 1 is June 1.
        assert_eq!(cells[0].month, 5);
        assert_eq!(cells[0].day, 31);
        assert!(!cells[0].in_month);
        assert_eq!(cells[1].month, 6);
        assert_eq!(cells[1].day, 1);
        assert!(cells[1].in_month);
        assert_eq!(cells.iter().filter(|c| c.is_selected).count(), 1);
        picker.next_month();
        assert_eq!(picker.month_year_label(), "July 2026");
        picker.prev_month();
        picker.prev_month();
        assert_eq!(picker.month_year_label(), "May 2026");
    }

    #[test]
    fn blur_normalizes_valid_value_and_keeps_invalid() {
        let mut form = ConfigFormState::default();
        form.set_field(ConfigField::BoothSpace, "40.5".to_string());
        form.normalize_field_on_blur(ConfigField::BoothSpace);
        assert_eq!(form.text(ConfigField::BoothSpace), "40.50");
        assert!(!form.is_invalid(ConfigField::BoothSpace));

        form.set_field(ConfigField::BoothSpace, "12.00".to_string());
        form.normalize_field_on_blur(ConfigField::BoothSpace);
        assert_eq!(form.text(ConfigField::BoothSpace), "12");
        assert!(!form.is_invalid(ConfigField::BoothSpace));

        form.set_field(ConfigField::BoothSpace, "oops".to_string());
        form.normalize_field_on_blur(ConfigField::BoothSpace);
        assert_eq!(form.text(ConfigField::BoothSpace), "oops");
        assert!(form.is_invalid(ConfigField::BoothSpace));
    }

    #[test]
    fn format_cents_and_capitalize_words() {
        assert_eq!(format_cents(0), "0");
        assert_eq!(format_cents(1200), "12");
        assert_eq!(format_cents(1234), "12.34");
        assert_eq!(format_cents(50), "0.50");
        assert_eq!(format_cents(5), "0.05");
        assert_eq!(format_cents(-1200), "-12");
        assert_eq!(format_cents(-1234), "-12.34");

        assert_eq!(capitalize_words("john doe"), "John Doe");
        assert_eq!(capitalize_words("123 main st"), "123 Main St");
        assert_eq!(capitalize_words("ford GT40"), "Ford GT40");
        assert_eq!(capitalize_words("bel-air"), "Bel-Air");
        assert_eq!(capitalize_words("f-150"), "F-150");
        assert_eq!(capitalize_words("jean-luc"), "Jean-Luc");
        assert_eq!(capitalize_words("McLaren"), "McLaren");
        assert_eq!(capitalize_words("  summer  cruise  "), "  Summer  Cruise  ");
        assert_eq!(capitalize_words(""), "");
    }
}
