//! Pure view-model state, formatting, filtering, and sorting logic for the
//! Owners, Vehicles, Vendors, and Shirts view tabs.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::people_table::{SortDirection, cmp_text_ci, format_due_usd};
use crate::person_form::format_phone_dashes;
use crate::registration::{PersonRegistration, TShirtSize};

/// Message shown when a populated secondary tab has zero rows matching active filters.
pub const NO_MATCHING_RECORDS: &str = "No matching records.";

/// Prefix rendered before active filter descriptions in printed report headers.
pub const FILTER_SUMMARY_PREFIX: &str = "Filter applied \u{2013} ";

/// Strips all non-ASCII-digit characters from a year filter input string.
pub fn sanitize_year_input(raw: &str) -> String {
    raw.chars().filter(char::is_ascii_digit).collect()
}

/// Parses a sanitized optional year string into `Option<i64>`.
pub fn parse_year_bound(raw: &str) -> Option<i64> {
    let digits = sanitize_year_input(raw);
    if digits.is_empty() {
        None
    } else {
        digits.parse::<i64>().ok()
    }
}

fn cmp_alpha_ci(a: &str, b: &str) -> Ordering {
    cmp_text_ci(a, b).then_with(|| a.cmp(b))
}

fn format_filter_summary(parts: &[(&str, String)]) -> Option<String> {
    if parts.is_empty() {
        return None;
    }
    let body = parts
        .iter()
        .map(|(col, val)| format!("{col}: {val}"))
        .collect::<Vec<_>>()
        .join("; ");
    Some(format!("{FILTER_SUMMARY_PREFIX}{body}"))
}

fn filter_tooltip(label: &str, summary: Option<String>) -> String {
    match summary {
        Some(value) => format!("Filter {label} (active: {value})."),
        None => format!("Filter {label}."),
    }
}

/// Single-select filter for boolean columns (`Member`, `Featured`) and presence columns (`Email`, `Phone`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum YesNoFilter {
    #[default]
    All,
    Yes,
    No,
}

impl YesNoFilter {
    /// Converts a Slint dropdown index (`0` = All, `1` = Yes, `2` = No).
    pub const fn from_index(index: i32) -> Self {
        match index {
            1 => Self::Yes,
            2 => Self::No,
            _ => Self::All,
        }
    }

    /// Returns the Slint dropdown index (`0` = All, `1` = Yes, `2` = No).
    pub const fn index(self) -> i32 {
        match self {
            Self::All => 0,
            Self::Yes => 1,
            Self::No => 2,
        }
    }

    /// Returns true when the filter restricts rows.
    pub const fn is_active(self) -> bool {
        !matches!(self, Self::All)
    }

    /// Matches a boolean flag against this filter.
    pub const fn matches_bool(self, value: bool) -> bool {
        match self {
            Self::All => true,
            Self::Yes => value,
            Self::No => !value,
        }
    }

    /// Matches an optional text value by presence (`Yes` = non-empty, `No` = blank).
    pub fn matches_presence(self, value: &str) -> bool {
        self.matches_bool(!value.trim().is_empty())
    }

    /// Returns the display summary value when active.
    pub const fn summary_value(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Yes => Some("Yes"),
            Self::No => Some("No"),
        }
    }
}

/// Single-select filter for the Shirts `Amt Due` column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AmtDueFilter {
    #[default]
    All,
    OwesMoney,
    NeedsRefund,
}

impl AmtDueFilter {
    /// Converts a Slint dropdown index (`0` = All, `1` = Owes money, `2` = Needs refund).
    pub const fn from_index(index: i32) -> Self {
        match index {
            1 => Self::OwesMoney,
            2 => Self::NeedsRefund,
            _ => Self::All,
        }
    }

    /// Returns the Slint dropdown index.
    pub const fn index(self) -> i32 {
        match self {
            Self::All => 0,
            Self::OwesMoney => 1,
            Self::NeedsRefund => 2,
        }
    }

    /// Returns true when the filter restricts rows.
    pub const fn is_active(self) -> bool {
        !matches!(self, Self::All)
    }

    /// Matches a balance due in integer cents (`> 0` owes money, `< 0` needs refund).
    pub const fn matches_cents(self, due_cents: i128) -> bool {
        match self {
            Self::All => true,
            Self::OwesMoney => due_cents > 0,
            Self::NeedsRefund => due_cents < 0,
        }
    }

    /// Returns the display summary value when active.
    pub const fn summary_value(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::OwesMoney => Some("Owes money"),
            Self::NeedsRefund => Some("Needs refund"),
        }
    }
}

/// Inclusive optional min-max range filter for vehicle model year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct YearRangeFilter {
    pub min: Option<i64>,
    pub max: Option<i64>,
}

impl YearRangeFilter {
    /// Returns true when at least one bound is set.
    pub const fn is_active(self) -> bool {
        self.min.is_some() || self.max.is_some()
    }

    /// Clears both bounds.
    pub fn clear(&mut self) {
        self.min = None;
        self.max = None;
    }

    /// Matches a vehicle year inclusively; if `min > max`, matches no rows.
    pub fn matches(self, year: i64) -> bool {
        let min_ok = self.min.is_none_or(|m| year >= m);
        let max_ok = self.max.is_none_or(|m| year <= m);
        min_ok && max_ok
    }

    /// Formats the active year range for header summaries and tooltips.
    pub fn summary_value(self) -> Option<String> {
        match (self.min, self.max) {
            (Some(lo), Some(hi)) => Some(format!("{lo}\u{2013}{hi}")),
            (Some(lo), None) => Some(format!(">= {lo}")),
            (None, Some(hi)) => Some(format!("<= {hi}")),
            (None, None) => None,
        }
    }
}

/// Multi-select filter matching any selected value (empty selection = clear/all).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MultiSelectFilter {
    selected: BTreeSet<String>,
}

impl MultiSelectFilter {
    /// Returns true when at least one value is selected.
    pub fn is_active(&self) -> bool {
        !self.selected.is_empty()
    }

    /// Returns true when `value` is currently selected.
    pub fn is_selected(&self, value: &str) -> bool {
        self.selected.contains(value)
    }

    /// Sets selection state for `value`.
    pub fn set_selected(&mut self, value: &str, selected: bool) {
        if selected {
            self.selected.insert(value.to_string());
        } else {
            self.selected.remove(value);
        }
    }

    /// Clears all selected values.
    pub fn clear(&mut self) {
        self.selected.clear();
    }

    /// Returns selected values sorted alphabetically case-insensitively.
    pub fn selected_sorted(&self) -> Vec<String> {
        let mut out: Vec<String> = self.selected.iter().cloned().collect();
        out.sort_by(|a, b| cmp_alpha_ci(a, b));
        out
    }

    /// Removes selected values that are not present in `valid`. Returns true if anything was pruned.
    pub fn prune_to(&mut self, valid: &BTreeSet<String>) -> bool {
        let before = self.selected.len();
        self.selected.retain(|v| valid.contains(v));
        self.selected.len() != before
    }

    /// Matches `value` (returns true when clear or when `value` is selected).
    pub fn matches(&self, value: &str) -> bool {
        self.selected.is_empty() || self.selected.contains(value)
    }

    /// Formats the selected values as a comma-space separated alphabetical list.
    pub fn summary_value(&self) -> Option<String> {
        if self.selected.is_empty() {
            None
        } else {
            Some(self.selected_sorted().join(", "))
        }
    }
}

/// Active filters for the Owners tab.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OwnersFilter {
    pub member: YesNoFilter,
    pub phone: YesNoFilter,
    pub email: YesNoFilter,
    pub amt_due: AmtDueFilter,
}

impl OwnersFilter {
    /// Returns true if any Owners column filter is active.
    pub const fn is_active(&self) -> bool {
        self.member.is_active()
            || self.phone.is_active()
            || self.email.is_active()
            || self.amt_due.is_active()
    }

    /// Clears all Owners filters.
    pub fn clear_all(&mut self) {
        *self = Self::default();
    }

    /// Clears the filter for a single column.
    pub fn clear_column(&mut self, column: OwnersSortColumn) {
        match column {
            OwnersSortColumn::Member => self.member = YesNoFilter::All,
            OwnersSortColumn::Phone => self.phone = YesNoFilter::All,
            OwnersSortColumn::Email => self.email = YesNoFilter::All,
            OwnersSortColumn::AmtDue => self.amt_due = AmtDueFilter::All,
            OwnersSortColumn::Name | OwnersSortColumn::VehicleNumbers => {}
        }
    }

    /// Returns whether `column` has an active filter.
    pub const fn column_is_active(&self, column: OwnersSortColumn) -> bool {
        match column {
            OwnersSortColumn::Member => self.member.is_active(),
            OwnersSortColumn::Phone => self.phone.is_active(),
            OwnersSortColumn::Email => self.email.is_active(),
            OwnersSortColumn::AmtDue => self.amt_due.is_active(),
            OwnersSortColumn::Name | OwnersSortColumn::VehicleNumbers => false,
        }
    }

    /// Returns the short summary value for `column` when active.
    pub fn column_summary(&self, column: OwnersSortColumn) -> Option<String> {
        match column {
            OwnersSortColumn::Member => self.member.summary_value().map(str::to_string),
            OwnersSortColumn::Phone => self.phone.summary_value().map(str::to_string),
            OwnersSortColumn::Email => self.email.summary_value().map(str::to_string),
            OwnersSortColumn::AmtDue => self.amt_due.summary_value().map(str::to_string),
            OwnersSortColumn::Name | OwnersSortColumn::VehicleNumbers => None,
        }
    }

    /// Returns the hover tooltip for `column`'s filter icon.
    pub fn column_tooltip(&self, column: OwnersSortColumn) -> String {
        filter_tooltip(column.label(), self.column_summary(column))
    }

    /// Matches an owner row against all active filters (logical AND).
    pub fn matches(&self, row: &OwnerRowData) -> bool {
        self.member.matches_bool(row.is_club_member)
            && self.phone.matches_presence(&row.phone_text)
            && self.email.matches_presence(&row.email_text)
            && self.amt_due.matches_cents(row.due_cents)
    }

    /// Returns the full report header filter summary, or `None` when clear.
    pub fn summary_text(&self) -> Option<String> {
        let mut parts = Vec::new();
        for col in [
            OwnersSortColumn::Member,
            OwnersSortColumn::Phone,
            OwnersSortColumn::Email,
            OwnersSortColumn::AmtDue,
        ] {
            if let Some(val) = self.column_summary(col) {
                parts.push((col.label(), val));
            }
        }
        format_filter_summary(&parts)
    }
}

/// Active filters for the Vehicles tab.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VehiclesFilter {
    pub year: YearRangeFilter,
    pub make: MultiSelectFilter,
    pub model: MultiSelectFilter,
    pub featured: YesNoFilter,
    pub member: YesNoFilter,
    pub phone: YesNoFilter,
}

impl VehiclesFilter {
    /// Returns true if any Vehicles column filter is active.
    pub fn is_active(&self) -> bool {
        self.year.is_active()
            || self.make.is_active()
            || self.model.is_active()
            || self.featured.is_active()
            || self.member.is_active()
            || self.phone.is_active()
    }

    /// Clears all Vehicles filters.
    pub fn clear_all(&mut self) {
        *self = Self::default();
    }

    /// Clears the filter for a single column.
    pub fn clear_column(&mut self, column: VehiclesSortColumn) {
        match column {
            VehiclesSortColumn::Year => self.year.clear(),
            VehiclesSortColumn::Make => self.make.clear(),
            VehiclesSortColumn::Model => self.model.clear(),
            VehiclesSortColumn::Featured => self.featured = YesNoFilter::All,
            VehiclesSortColumn::Member => self.member = YesNoFilter::All,
            VehiclesSortColumn::Phone => self.phone = YesNoFilter::All,
            VehiclesSortColumn::CarNumber | VehiclesSortColumn::Name => {}
        }
    }

    /// Returns whether `column` has an active filter.
    pub fn column_is_active(&self, column: VehiclesSortColumn) -> bool {
        match column {
            VehiclesSortColumn::Year => self.year.is_active(),
            VehiclesSortColumn::Make => self.make.is_active(),
            VehiclesSortColumn::Model => self.model.is_active(),
            VehiclesSortColumn::Featured => self.featured.is_active(),
            VehiclesSortColumn::Member => self.member.is_active(),
            VehiclesSortColumn::Phone => self.phone.is_active(),
            VehiclesSortColumn::CarNumber | VehiclesSortColumn::Name => false,
        }
    }

    /// Returns the short summary value for `column` when active.
    pub fn column_summary(&self, column: VehiclesSortColumn) -> Option<String> {
        match column {
            VehiclesSortColumn::Year => self.year.summary_value(),
            VehiclesSortColumn::Make => self.make.summary_value(),
            VehiclesSortColumn::Model => self.model.summary_value(),
            VehiclesSortColumn::Featured => self.featured.summary_value().map(str::to_string),
            VehiclesSortColumn::Member => self.member.summary_value().map(str::to_string),
            VehiclesSortColumn::Phone => self.phone.summary_value().map(str::to_string),
            VehiclesSortColumn::CarNumber | VehiclesSortColumn::Name => None,
        }
    }

    /// Returns the hover tooltip for `column`'s filter icon.
    pub fn column_tooltip(&self, column: VehiclesSortColumn) -> String {
        filter_tooltip(column.label(), self.column_summary(column))
    }

    /// Matches a vehicle row against all active filters (logical AND).
    pub fn matches(&self, row: &VehicleRowData) -> bool {
        self.year.matches(row.year)
            && self.make.matches(&row.make)
            && self.model.matches(&row.model)
            && self.featured.matches_bool(row.is_featured)
            && self.member.matches_bool(row.is_club_member)
            && self.phone.matches_presence(&row.phone_text)
    }

    /// Returns the full report header filter summary, or `None` when clear.
    pub fn summary_text(&self) -> Option<String> {
        let mut parts = Vec::new();
        for col in [
            VehiclesSortColumn::Year,
            VehiclesSortColumn::Make,
            VehiclesSortColumn::Model,
            VehiclesSortColumn::Featured,
            VehiclesSortColumn::Member,
            VehiclesSortColumn::Phone,
        ] {
            if let Some(val) = self.column_summary(col) {
                parts.push((col.label(), val));
            }
        }
        format_filter_summary(&parts)
    }
}

/// Active filters for the Vendors tab.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VendorsFilter {
    pub phone: YesNoFilter,
    pub amt_due: AmtDueFilter,
}

impl VendorsFilter {
    /// Returns true if any Vendors column filter is active.
    pub const fn is_active(&self) -> bool {
        self.phone.is_active() || self.amt_due.is_active()
    }

    /// Clears all Vendors filters.
    pub fn clear_all(&mut self) {
        *self = Self::default();
    }

    /// Clears the filter for a single column.
    pub fn clear_column(&mut self, column: VendorsSortColumn) {
        match column {
            VendorsSortColumn::Phone => self.phone = YesNoFilter::All,
            VendorsSortColumn::AmtDue => self.amt_due = AmtDueFilter::All,
            _ => {}
        }
    }

    /// Returns whether `column` has an active filter.
    pub const fn column_is_active(&self, column: VendorsSortColumn) -> bool {
        match column {
            VendorsSortColumn::Phone => self.phone.is_active(),
            VendorsSortColumn::AmtDue => self.amt_due.is_active(),
            _ => false,
        }
    }

    /// Returns the short summary value for `column` when active.
    pub fn column_summary(&self, column: VendorsSortColumn) -> Option<String> {
        match column {
            VendorsSortColumn::Phone => self.phone.summary_value().map(str::to_string),
            VendorsSortColumn::AmtDue => self.amt_due.summary_value().map(str::to_string),
            _ => None,
        }
    }

    /// Returns the hover tooltip for `column`'s filter icon.
    pub fn column_tooltip(&self, column: VendorsSortColumn) -> String {
        filter_tooltip(column.label(), self.column_summary(column))
    }

    /// Matches a vendor row against all active filters (logical AND).
    pub fn matches(&self, row: &VendorRowData) -> bool {
        self.phone.matches_presence(&row.phone_text) && self.amt_due.matches_cents(row.due_cents)
    }

    /// Returns the full report header filter summary, or `None` when clear.
    pub fn summary_text(&self) -> Option<String> {
        let mut parts = Vec::new();
        for col in [VendorsSortColumn::Phone, VendorsSortColumn::AmtDue] {
            if let Some(val) = self.column_summary(col) {
                parts.push((col.label(), val));
            }
        }
        format_filter_summary(&parts)
    }
}

/// Active filters for the Shirts tab.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TShirtsFilter {
    pub phone: YesNoFilter,
    pub amt_due: AmtDueFilter,
}

impl TShirtsFilter {
    /// Returns true if any Shirts column filter is active.
    pub const fn is_active(&self) -> bool {
        self.phone.is_active() || self.amt_due.is_active()
    }

    /// Clears all Shirts filters.
    pub fn clear_all(&mut self) {
        *self = Self::default();
    }

    /// Clears the filter for a single column.
    pub fn clear_column(&mut self, column: TShirtsSortColumn) {
        match column {
            TShirtsSortColumn::Phone => self.phone = YesNoFilter::All,
            TShirtsSortColumn::AmtDue => self.amt_due = AmtDueFilter::All,
            _ => {}
        }
    }

    /// Returns whether `column` has an active filter.
    pub const fn column_is_active(&self, column: TShirtsSortColumn) -> bool {
        match column {
            TShirtsSortColumn::Phone => self.phone.is_active(),
            TShirtsSortColumn::AmtDue => self.amt_due.is_active(),
            _ => false,
        }
    }

    /// Returns the short summary value for `column` when active.
    pub fn column_summary(&self, column: TShirtsSortColumn) -> Option<String> {
        match column {
            TShirtsSortColumn::Phone => self.phone.summary_value().map(str::to_string),
            TShirtsSortColumn::AmtDue => self.amt_due.summary_value().map(str::to_string),
            _ => None,
        }
    }

    /// Returns the hover tooltip for `column`'s filter icon.
    pub fn column_tooltip(&self, column: TShirtsSortColumn) -> String {
        filter_tooltip(column.label(), self.column_summary(column))
    }

    /// Matches a shirt row against all active filters (logical AND).
    pub fn matches(&self, row: &TShirtRowData) -> bool {
        self.phone.matches_presence(&row.phone_text) && self.amt_due.matches_cents(row.due_cents)
    }

    /// Returns the full report header filter summary, or `None` when clear.
    pub fn summary_text(&self) -> Option<String> {
        let mut parts = Vec::new();
        for col in [TShirtsSortColumn::Phone, TShirtsSortColumn::AmtDue] {
            if let Some(val) = self.column_summary(col) {
                parts.push((col.label(), val));
            }
        }
        format_filter_summary(&parts)
    }
}

/// Formats a vehicle count with singular or plural noun (`"1 vehicle"` or `"N vehicles"`).
pub fn format_vehicle_count(count: usize) -> String {
    if count == 1 {
        "1 vehicle".to_string()
    } else {
        format!("{count} vehicles")
    }
}

/// Summary totals computed over the currently visible (filtered) Owners rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnersTableTotals {
    pub owner_count: usize,
    pub member_count: usize,
    pub vehicle_count: usize,
    pub total_due_cents: i128,
    pub name_text: String,
    pub member_text: String,
    pub vehicles_text: String,
    pub amt_due_text: String,
    pub is_overpaid: bool,
}

impl OwnersTableTotals {
    /// Returns the report totals row cells matching `OWNERS_COLUMNS`.
    pub fn to_report_cells(&self) -> Vec<String> {
        vec![
            self.name_text.clone(),
            self.member_text.clone(),
            String::new(),
            String::new(),
            self.vehicles_text.clone(),
            self.amt_due_text.clone(),
        ]
    }
}

/// Summary totals computed over the currently visible (filtered) Vehicles rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehiclesTableTotals {
    pub total_vehicles: usize,
    pub featured_vehicles: usize,
    pub member_vehicles: usize,
    pub car_number_text: String,
    pub vehicles_text: String,
    pub featured_text: String,
    pub member_text: String,
}

impl VehiclesTableTotals {
    /// Returns the report totals row cells matching `VEHICLES_COLUMNS`.
    pub fn to_report_cells(&self) -> Vec<String> {
        vec![
            self.car_number_text.clone(),
            String::new(),
            self.vehicles_text.clone(),
            String::new(),
            String::new(),
            self.featured_text.clone(),
            self.member_text.clone(),
            String::new(),
        ]
    }
}

/// Summary totals computed over the currently visible (filtered) Vendors rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VendorsTableTotals {
    pub booth_count: usize,
    pub total_spaces: i128,
    pub total_due_cents: i128,
    pub name_text: String,
    pub spaces_text: String,
    pub amt_due_text: String,
    pub is_overpaid: bool,
}

impl VendorsTableTotals {
    /// Returns the report totals row cells matching `VENDORS_COLUMNS`.
    pub fn to_report_cells(&self) -> Vec<String> {
        vec![
            self.name_text.clone(),
            String::new(),
            String::new(),
            self.spaces_text.clone(),
            String::new(),
            self.amt_due_text.clone(),
        ]
    }
}

/// Summary totals computed over the currently visible (filtered) Shirts rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TShirtsTableTotals {
    pub person_count: usize,
    pub size_totals: [i128; 6],
    pub total_due_cents: i128,
    pub name_text: String,
    pub size_texts: [String; 6],
    pub amt_due_text: String,
    pub is_overpaid: bool,
}

impl TShirtsTableTotals {
    /// Returns the report totals row cells matching `TSHIRTS_COLUMNS`.
    pub fn to_report_cells(&self) -> Vec<String> {
        let mut cells = Vec::with_capacity(9);
        cells.push(self.name_text.clone());
        cells.push(String::new());
        cells.extend(self.size_texts.iter().cloned());
        cells.push(self.amt_due_text.clone());
        cells
    }
}

fn format_optional_phone(phone: Option<&str>) -> String {
    phone.map(format_phone_dashes).unwrap_or_default()
}

fn compare_direction(primary: Ordering, direction: SortDirection) -> Ordering {
    match direction {
        SortDirection::Ascending => primary,
        SortDirection::Descending => primary.reverse(),
    }
}

fn compare_name_then_id(
    a_last: &str,
    a_first: &str,
    a_id: i64,
    b_last: &str,
    b_first: &str,
    b_id: i64,
) -> Ordering {
    cmp_text_ci(a_last, b_last)
        .then_with(|| cmp_text_ci(a_first, b_first))
        .then_with(|| a_id.cmp(&b_id))
}

// ============================================================================
// Owners table
// ============================================================================

/// Sortable columns displayed in the Owners tab table in left-to-right order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OwnersSortColumn {
    Name = 0,
    Member = 1,
    Phone = 2,
    Email = 3,
    VehicleNumbers = 4,
    AmtDue = 5,
}

impl OwnersSortColumn {
    /// All Owners table columns in display order.
    pub const ALL: [Self; 6] = [
        Self::Name,
        Self::Member,
        Self::Phone,
        Self::Email,
        Self::VehicleNumbers,
        Self::AmtDue,
    ];

    /// Converts a Slint column index (`0..=5`) to an `OwnersSortColumn`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Name),
            1 => Some(Self::Member),
            2 => Some(Self::Phone),
            3 => Some(Self::Email),
            4 => Some(Self::VehicleNumbers),
            5 => Some(Self::AmtDue),
            _ => None,
        }
    }

    /// Returns the zero-based column index used by Slint callbacks.
    pub const fn index(self) -> i32 {
        self as i32
    }

    /// Returns the column header label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Member => "Member",
            Self::Phone => "Phone",
            Self::Email => "Email",
            Self::VehicleNumbers => "Vehicle Numbers",
            Self::AmtDue => "Amt Due",
        }
    }

    /// Returns the descriptive hover tooltip for this column header.
    pub const fn tooltip(self) -> &'static str {
        match self {
            Self::Name => "Sort by owner name (Last, First).",
            Self::Member => "Sort by club membership status.",
            Self::Phone => "Sort by phone number.",
            Self::Email => "Sort by email address.",
            Self::VehicleNumbers => "Sort by assigned car numbers.",
            Self::AmtDue => "Sort by overall amount due.",
        }
    }

    /// Returns true if this column supports filtering.
    pub const fn is_filterable(self) -> bool {
        matches!(
            self,
            Self::Member | Self::Phone | Self::Email | Self::AmtDue
        )
    }
}

/// Computed display and sort data for a single row in the Owners table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerRowData {
    pub person_id: i64,
    pub first_name: String,
    pub last_name: String,
    pub display_name: String,
    pub is_club_member: bool,
    pub phone_text: String,
    pub email_text: String,
    pub car_numbers: Vec<i64>,
    pub vehicle_numbers_text: String,
    pub due_cents: i128,
    pub due_text: String,
    pub is_overpaid: bool,
}

impl OwnerRowData {
    /// Builds owner rows for every person who owns at least one vehicle.
    pub fn from_registrations(registrations: &[PersonRegistration]) -> Vec<Self> {
        registrations
            .iter()
            .filter(|reg| !reg.vehicles.is_empty())
            .map(|reg| {
                let mut car_numbers: Vec<i64> = reg.vehicles.iter().map(|v| v.car_number).collect();
                car_numbers.sort_unstable();
                let vehicle_numbers_text = car_numbers
                    .iter()
                    .map(i64::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                let due_cents =
                    i128::from(reg.fees_due_cents) - i128::from(reg.person.fees_paid_cents);
                let due_text = format_due_usd(due_cents);
                let is_overpaid = due_cents < 0;
                Self {
                    person_id: reg.person.id,
                    first_name: reg.person.first_name.clone(),
                    last_name: reg.person.last_name.clone(),
                    display_name: format!("{}, {}", reg.person.last_name, reg.person.first_name),
                    is_club_member: reg.person.is_club_member,
                    phone_text: format_optional_phone(reg.person.phone.as_deref()),
                    email_text: reg.person.email.clone().unwrap_or_default(),
                    car_numbers,
                    vehicle_numbers_text,
                    due_cents,
                    due_text,
                    is_overpaid,
                }
            })
            .collect()
    }
}

fn compare_owner_rows(
    column: OwnersSortColumn,
    direction: SortDirection,
    a: &OwnerRowData,
    b: &OwnerRowData,
) -> Ordering {
    let primary = match column {
        OwnersSortColumn::Name => cmp_text_ci(&a.last_name, &b.last_name)
            .then_with(|| cmp_text_ci(&a.first_name, &b.first_name)),
        // Club members appear first on ascending sort.
        OwnersSortColumn::Member => b.is_club_member.cmp(&a.is_club_member),
        OwnersSortColumn::Phone => cmp_text_ci(&a.phone_text, &b.phone_text),
        OwnersSortColumn::Email => cmp_text_ci(&a.email_text, &b.email_text),
        OwnersSortColumn::VehicleNumbers => a.car_numbers.cmp(&b.car_numbers),
        OwnersSortColumn::AmtDue => a.due_cents.cmp(&b.due_cents),
    };
    compare_direction(primary, direction).then_with(|| {
        compare_name_then_id(
            &a.last_name,
            &a.first_name,
            a.person_id,
            &b.last_name,
            &b.first_name,
            b.person_id,
        )
    })
}

/// Holds the current rows, filter state, and in-memory sort state for the Owners tab table.
#[derive(Debug, Clone)]
pub struct OwnersTableState {
    all_rows: Vec<OwnerRowData>,
    rows: Vec<OwnerRowData>,
    filter: OwnersFilter,
    sort_column: OwnersSortColumn,
    sort_direction: SortDirection,
}

impl Default for OwnersTableState {
    fn default() -> Self {
        Self {
            all_rows: Vec::new(),
            rows: Vec::new(),
            filter: OwnersFilter::default(),
            sort_column: OwnersSortColumn::Name,
            sort_direction: SortDirection::Ascending,
        }
    }
}

impl OwnersTableState {
    /// Clears rows, clears filters, and resets sorting to `Name` ascending.
    pub fn reset(&mut self) {
        self.all_rows.clear();
        self.rows.clear();
        self.filter.clear_all();
        self.sort_column = OwnersSortColumn::Name;
        self.sort_direction = SortDirection::Ascending;
    }

    /// Replaces table rows, applies active filters, and sorts them with the current column and direction.
    pub fn set_rows(&mut self, rows: Vec<OwnerRowData>) {
        self.all_rows = rows;
        self.apply_filter_and_sort();
    }

    /// Returns the active filter state.
    pub const fn filter(&self) -> &OwnersFilter {
        &self.filter
    }

    /// Returns a mutable reference to the filter state.
    pub fn filter_mut(&mut self) -> &mut OwnersFilter {
        &mut self.filter
    }

    /// Replaces the active filter and refreshes filtered/sorted rows.
    pub fn set_filter(&mut self, filter: OwnersFilter) {
        self.filter = filter;
        self.apply_filter_and_sort();
    }

    /// Re-applies the active filter and sort order to the stored rows.
    pub fn refresh(&mut self) {
        self.apply_filter_and_sort();
    }

    /// Returns true if any column filter is active.
    pub const fn has_active_filter(&self) -> bool {
        self.filter.is_active()
    }

    /// Returns the empty-state message distinguishing empty database from zero filtered matches.
    pub fn empty_message(&self) -> &'static str {
        if self.rows.is_empty() && !self.all_rows.is_empty() {
            NO_MATCHING_RECORDS
        } else {
            "No owners registered."
        }
    }

    /// Updates sort state when a column header is clicked and re-sorts the rows.
    pub fn click_header(&mut self, column: OwnersSortColumn) {
        if self.sort_column == column {
            self.sort_direction = self.sort_direction.toggle();
        } else {
            self.sort_column = column;
            self.sort_direction = SortDirection::Ascending;
        }
        self.sort_rows();
    }

    /// Sets the sort column and direction explicitly and re-sorts the rows.
    pub fn set_sort(&mut self, column: OwnersSortColumn, direction: SortDirection) {
        self.sort_column = column;
        self.sort_direction = direction;
        self.sort_rows();
    }

    /// Returns the currently sorted column.
    pub const fn sort_column(&self) -> OwnersSortColumn {
        self.sort_column
    }

    /// Returns the current sort direction.
    pub const fn sort_direction(&self) -> SortDirection {
        self.sort_direction
    }

    /// Returns the filtered and sorted rows.
    pub fn rows(&self) -> &[OwnerRowData] {
        &self.rows
    }

    /// Returns column totals over the currently visible (filtered) rows, or `None` when empty.
    pub fn totals(&self) -> Option<OwnersTableTotals> {
        if self.rows.is_empty() {
            return None;
        }
        let owner_count = self.rows.len();
        let member_count = self.rows.iter().filter(|r| r.is_club_member).count();
        let vehicle_count: usize = self.rows.iter().map(|r| r.car_numbers.len()).sum();
        let total_due_cents: i128 = self.rows.iter().map(|r| r.due_cents).sum();
        Some(OwnersTableTotals {
            owner_count,
            member_count,
            vehicle_count,
            total_due_cents,
            name_text: format!("Total ({owner_count})"),
            member_text: member_count.to_string(),
            vehicles_text: format_vehicle_count(vehicle_count),
            amt_due_text: format_due_usd(total_due_cents),
            is_overpaid: total_due_cents < 0,
        })
    }

    fn apply_filter_and_sort(&mut self) {
        self.rows = self
            .all_rows
            .iter()
            .filter(|row| self.filter.matches(row))
            .cloned()
            .collect();
        self.sort_rows();
    }

    fn sort_rows(&mut self) {
        let column = self.sort_column;
        let direction = self.sort_direction;
        self.rows
            .sort_by(|a, b| compare_owner_rows(column, direction, a, b));
    }
}

// ============================================================================
// Vehicles table
// ============================================================================

/// Sortable columns displayed in the Vehicles tab table in left-to-right order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VehiclesSortColumn {
    CarNumber = 0,
    Year = 1,
    Make = 2,
    Model = 3,
    Name = 4,
    Featured = 5,
    Member = 6,
    Phone = 7,
}

impl VehiclesSortColumn {
    /// All Vehicles table columns in display order.
    pub const ALL: [Self; 8] = [
        Self::CarNumber,
        Self::Year,
        Self::Make,
        Self::Model,
        Self::Name,
        Self::Featured,
        Self::Member,
        Self::Phone,
    ];

    /// Converts a Slint column index (`0..=7`) to a `VehiclesSortColumn`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::CarNumber),
            1 => Some(Self::Year),
            2 => Some(Self::Make),
            3 => Some(Self::Model),
            4 => Some(Self::Name),
            5 => Some(Self::Featured),
            6 => Some(Self::Member),
            7 => Some(Self::Phone),
            _ => None,
        }
    }

    /// Returns the zero-based column index used by Slint callbacks.
    pub const fn index(self) -> i32 {
        self as i32
    }

    /// Returns the column header label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::CarNumber => "Car Number",
            Self::Featured => "Featured",
            Self::Year => "Year",
            Self::Make => "Make",
            Self::Model => "Model",
            Self::Name => "Name",
            Self::Member => "Member",
            Self::Phone => "Phone",
        }
    }

    /// Returns the descriptive hover tooltip for this column header.
    pub const fn tooltip(self) -> &'static str {
        match self {
            Self::CarNumber => "Sort by assigned car number.",
            Self::Featured => "Sort by featured vehicle status.",
            Self::Year => "Sort by vehicle year.",
            Self::Make => "Sort by vehicle make.",
            Self::Model => "Sort by vehicle model.",
            Self::Name => "Sort by owner name (Last, First).",
            Self::Member => "Sort by owner club membership status.",
            Self::Phone => "Sort by owner phone number.",
        }
    }

    /// Returns true if this column supports filtering.
    pub const fn is_filterable(self) -> bool {
        matches!(
            self,
            Self::Year | Self::Make | Self::Model | Self::Featured | Self::Member | Self::Phone
        )
    }
}

/// Computed display and sort data for a single row in the Vehicles table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehicleRowData {
    pub vehicle_id: i64,
    pub person_id: i64,
    pub car_number: i64,
    pub is_featured: bool,
    pub year: i64,
    pub make: String,
    pub model: String,
    pub first_name: String,
    pub last_name: String,
    pub display_name: String,
    pub is_club_member: bool,
    pub phone_text: String,
}

impl VehicleRowData {
    /// Builds one vehicle row for every registered vehicle across all people.
    pub fn from_registrations(registrations: &[PersonRegistration]) -> Vec<Self> {
        let mut rows = Vec::new();
        for reg in registrations {
            let display_name = format!("{}, {}", reg.person.last_name, reg.person.first_name);
            let phone_text = format_optional_phone(reg.person.phone.as_deref());
            for vehicle in &reg.vehicles {
                rows.push(Self {
                    vehicle_id: vehicle.id,
                    person_id: reg.person.id,
                    car_number: vehicle.car_number,
                    is_featured: vehicle.is_featured,
                    year: vehicle.year,
                    make: vehicle.make.clone(),
                    model: vehicle.model.clone(),
                    first_name: reg.person.first_name.clone(),
                    last_name: reg.person.last_name.clone(),
                    display_name: display_name.clone(),
                    is_club_member: reg.person.is_club_member,
                    phone_text: phone_text.clone(),
                });
            }
        }
        rows
    }
}

fn compare_vehicle_rows(
    column: VehiclesSortColumn,
    direction: SortDirection,
    a: &VehicleRowData,
    b: &VehicleRowData,
) -> Ordering {
    let primary = match column {
        VehiclesSortColumn::CarNumber => a.car_number.cmp(&b.car_number),
        // Featured vehicles appear first on ascending sort.
        VehiclesSortColumn::Featured => b.is_featured.cmp(&a.is_featured),
        VehiclesSortColumn::Year => a.year.cmp(&b.year),
        VehiclesSortColumn::Make => cmp_text_ci(&a.make, &b.make),
        VehiclesSortColumn::Model => cmp_text_ci(&a.model, &b.model),
        VehiclesSortColumn::Name => cmp_text_ci(&a.last_name, &b.last_name)
            .then_with(|| cmp_text_ci(&a.first_name, &b.first_name)),
        // Club members appear first on ascending sort.
        VehiclesSortColumn::Member => b.is_club_member.cmp(&a.is_club_member),
        VehiclesSortColumn::Phone => cmp_text_ci(&a.phone_text, &b.phone_text),
    };
    compare_direction(primary, direction)
        .then_with(|| a.car_number.cmp(&b.car_number))
        .then_with(|| a.vehicle_id.cmp(&b.vehicle_id))
}

/// Holds the current rows, filter state, and in-memory sort state for the Vehicles tab table.
#[derive(Debug, Clone)]
pub struct VehiclesTableState {
    all_rows: Vec<VehicleRowData>,
    rows: Vec<VehicleRowData>,
    filter: VehiclesFilter,
    sort_column: VehiclesSortColumn,
    sort_direction: SortDirection,
}

impl Default for VehiclesTableState {
    fn default() -> Self {
        Self {
            all_rows: Vec::new(),
            rows: Vec::new(),
            filter: VehiclesFilter::default(),
            sort_column: VehiclesSortColumn::CarNumber,
            sort_direction: SortDirection::Ascending,
        }
    }
}

impl VehiclesTableState {
    /// Clears rows, clears filters, and resets sorting to `Car Number` ascending.
    pub fn reset(&mut self) {
        self.all_rows.clear();
        self.rows.clear();
        self.filter.clear_all();
        self.sort_column = VehiclesSortColumn::CarNumber;
        self.sort_direction = SortDirection::Ascending;
    }

    /// Replaces table rows, prunes stale Make/Model selections, filters, and sorts.
    pub fn set_rows(&mut self, rows: Vec<VehicleRowData>) {
        self.all_rows = rows;
        let valid_makes: BTreeSet<String> = self.all_rows.iter().map(|r| r.make.clone()).collect();
        let valid_models: BTreeSet<String> =
            self.all_rows.iter().map(|r| r.model.clone()).collect();
        self.filter.make.prune_to(&valid_makes);
        self.filter.model.prune_to(&valid_models);
        self.apply_filter_and_sort();
    }

    /// Returns the active filter state.
    pub const fn filter(&self) -> &VehiclesFilter {
        &self.filter
    }

    /// Returns a mutable reference to the filter state.
    pub fn filter_mut(&mut self) -> &mut VehiclesFilter {
        &mut self.filter
    }

    /// Replaces the active filter and refreshes filtered/sorted rows.
    pub fn set_filter(&mut self, filter: VehiclesFilter) {
        self.filter = filter;
        self.apply_filter_and_sort();
    }

    /// Re-applies the active filter and sort order to the stored rows.
    pub fn refresh(&mut self) {
        self.apply_filter_and_sort();
    }

    /// Returns true if any column filter is active.
    pub fn has_active_filter(&self) -> bool {
        self.filter.is_active()
    }

    /// Returns all unique vehicle makes in the show sorted alphabetically case-insensitively.
    pub fn available_makes(&self) -> Vec<String> {
        let unique: BTreeSet<String> = self.all_rows.iter().map(|r| r.make.clone()).collect();
        let mut list: Vec<String> = unique.into_iter().collect();
        list.sort_by(|a, b| cmp_alpha_ci(a, b));
        list
    }

    /// Returns all unique vehicle models in the show sorted alphabetically case-insensitively.
    pub fn available_models(&self) -> Vec<String> {
        let unique: BTreeSet<String> = self.all_rows.iter().map(|r| r.model.clone()).collect();
        let mut list: Vec<String> = unique.into_iter().collect();
        list.sort_by(|a, b| cmp_alpha_ci(a, b));
        list
    }

    /// Returns the empty-state message distinguishing empty database from zero filtered matches.
    pub fn empty_message(&self) -> &'static str {
        if self.rows.is_empty() && !self.all_rows.is_empty() {
            NO_MATCHING_RECORDS
        } else {
            "No vehicles registered."
        }
    }

    /// Updates sort state when a column header is clicked and re-sorts the rows.
    pub fn click_header(&mut self, column: VehiclesSortColumn) {
        if self.sort_column == column {
            self.sort_direction = self.sort_direction.toggle();
        } else {
            self.sort_column = column;
            self.sort_direction = SortDirection::Ascending;
        }
        self.sort_rows();
    }

    /// Sets the sort column and direction explicitly and re-sorts the rows.
    pub fn set_sort(&mut self, column: VehiclesSortColumn, direction: SortDirection) {
        self.sort_column = column;
        self.sort_direction = direction;
        self.sort_rows();
    }

    /// Returns the currently sorted column.
    pub const fn sort_column(&self) -> VehiclesSortColumn {
        self.sort_column
    }

    /// Returns the current sort direction.
    pub const fn sort_direction(&self) -> SortDirection {
        self.sort_direction
    }

    /// Returns the filtered and sorted rows.
    pub fn rows(&self) -> &[VehicleRowData] {
        &self.rows
    }

    /// Returns column totals over the currently visible (filtered) rows, or `None` when empty.
    pub fn totals(&self) -> Option<VehiclesTableTotals> {
        if self.rows.is_empty() {
            return None;
        }
        let total_vehicles = self.rows.len();
        let featured_vehicles = self.rows.iter().filter(|r| r.is_featured).count();
        let member_vehicles = self.rows.iter().filter(|r| r.is_club_member).count();
        Some(VehiclesTableTotals {
            total_vehicles,
            featured_vehicles,
            member_vehicles,
            car_number_text: "Total".to_string(),
            vehicles_text: format_vehicle_count(total_vehicles),
            featured_text: featured_vehicles.to_string(),
            member_text: member_vehicles.to_string(),
        })
    }

    fn apply_filter_and_sort(&mut self) {
        self.rows = self
            .all_rows
            .iter()
            .filter(|row| self.filter.matches(row))
            .cloned()
            .collect();
        self.sort_rows();
    }

    fn sort_rows(&mut self) {
        let column = self.sort_column;
        let direction = self.sort_direction;
        self.rows
            .sort_by(|a, b| compare_vehicle_rows(column, direction, a, b));
    }
}

// ============================================================================
// Vendors table
// ============================================================================

/// Sortable columns displayed in the Vendors tab table in left-to-right order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VendorsSortColumn {
    Name = 0,
    Company = 1,
    Phone = 2,
    Spaces = 3,
    Description = 4,
    AmtDue = 5,
}

impl VendorsSortColumn {
    /// All Vendors table columns in display order.
    pub const ALL: [Self; 6] = [
        Self::Name,
        Self::Company,
        Self::Phone,
        Self::Spaces,
        Self::Description,
        Self::AmtDue,
    ];

    /// Converts a Slint column index (`0..=5`) to a `VendorsSortColumn`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Name),
            1 => Some(Self::Company),
            2 => Some(Self::Phone),
            3 => Some(Self::Spaces),
            4 => Some(Self::Description),
            5 => Some(Self::AmtDue),
            _ => None,
        }
    }

    /// Returns the zero-based column index used by Slint callbacks.
    pub const fn index(self) -> i32 {
        self as i32
    }

    /// Returns the column header label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Company => "Company",
            Self::Phone => "Phone",
            Self::Spaces => "Spaces",
            Self::Description => "Description",
            Self::AmtDue => "Amt Due",
        }
    }

    /// Returns the descriptive hover tooltip for this column header.
    pub const fn tooltip(self) -> &'static str {
        match self {
            Self::Name => "Sort by vendor name (Last, First).",
            Self::Company => "Sort by company name.",
            Self::Phone => "Sort by phone number.",
            Self::Spaces => "Sort by booth space count.",
            Self::Description => "Sort by booth description.",
            Self::AmtDue => "Sort by overall amount due.",
        }
    }

    /// Returns true if this column supports filtering.
    pub const fn is_filterable(self) -> bool {
        matches!(self, Self::Phone | Self::AmtDue)
    }
}

/// Computed display and sort data for a single row in the Vendors table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VendorRowData {
    pub booth_id: i64,
    pub person_id: i64,
    pub first_name: String,
    pub last_name: String,
    pub display_name: String,
    pub company_text: String,
    pub phone_text: String,
    pub quantity: i64,
    pub description: String,
    pub due_cents: i128,
    pub due_text: String,
    pub is_overpaid: bool,
}

impl VendorRowData {
    /// Builds one vendor row for every vendor booth record across all people.
    pub fn from_registrations(registrations: &[PersonRegistration]) -> Vec<Self> {
        let mut rows = Vec::new();
        for reg in registrations {
            let display_name = format!("{}, {}", reg.person.last_name, reg.person.first_name);
            let phone_text = format_optional_phone(reg.person.phone.as_deref());
            let due_cents = i128::from(reg.fees_due_cents) - i128::from(reg.person.fees_paid_cents);
            let due_text = format_due_usd(due_cents);
            let is_overpaid = due_cents < 0;
            for booth in &reg.vendor_booths {
                rows.push(Self {
                    booth_id: booth.id,
                    person_id: reg.person.id,
                    first_name: reg.person.first_name.clone(),
                    last_name: reg.person.last_name.clone(),
                    display_name: display_name.clone(),
                    company_text: booth.company_name.clone().unwrap_or_default(),
                    phone_text: phone_text.clone(),
                    quantity: booth.quantity,
                    description: booth.description.clone(),
                    due_cents,
                    due_text: due_text.clone(),
                    is_overpaid,
                });
            }
        }
        rows
    }
}

fn compare_vendor_rows(
    column: VendorsSortColumn,
    direction: SortDirection,
    a: &VendorRowData,
    b: &VendorRowData,
) -> Ordering {
    let primary = match column {
        VendorsSortColumn::Name => cmp_text_ci(&a.last_name, &b.last_name)
            .then_with(|| cmp_text_ci(&a.first_name, &b.first_name)),
        VendorsSortColumn::Company => cmp_text_ci(&a.company_text, &b.company_text),
        VendorsSortColumn::Phone => cmp_text_ci(&a.phone_text, &b.phone_text),
        VendorsSortColumn::Spaces => a.quantity.cmp(&b.quantity),
        VendorsSortColumn::Description => cmp_text_ci(&a.description, &b.description),
        VendorsSortColumn::AmtDue => a.due_cents.cmp(&b.due_cents),
    };
    compare_direction(primary, direction).then_with(|| {
        compare_name_then_id(
            &a.last_name,
            &a.first_name,
            a.booth_id,
            &b.last_name,
            &b.first_name,
            b.booth_id,
        )
    })
}

/// Holds the current rows, filter state, and in-memory sort state for the Vendors tab table.
#[derive(Debug, Clone)]
pub struct VendorsTableState {
    all_rows: Vec<VendorRowData>,
    rows: Vec<VendorRowData>,
    filter: VendorsFilter,
    sort_column: VendorsSortColumn,
    sort_direction: SortDirection,
}

impl Default for VendorsTableState {
    fn default() -> Self {
        Self {
            all_rows: Vec::new(),
            rows: Vec::new(),
            filter: VendorsFilter::default(),
            sort_column: VendorsSortColumn::Name,
            sort_direction: SortDirection::Ascending,
        }
    }
}

impl VendorsTableState {
    /// Clears rows, clears filters, and resets sorting to `Name` ascending.
    pub fn reset(&mut self) {
        self.all_rows.clear();
        self.rows.clear();
        self.filter.clear_all();
        self.sort_column = VendorsSortColumn::Name;
        self.sort_direction = SortDirection::Ascending;
    }

    /// Replaces table rows, applies active filters, and sorts them with the current column and direction.
    pub fn set_rows(&mut self, rows: Vec<VendorRowData>) {
        self.all_rows = rows;
        self.apply_filter_and_sort();
    }

    /// Returns the active filter state.
    pub const fn filter(&self) -> &VendorsFilter {
        &self.filter
    }

    /// Returns a mutable reference to the filter state.
    pub fn filter_mut(&mut self) -> &mut VendorsFilter {
        &mut self.filter
    }

    /// Replaces the active filter and refreshes filtered/sorted rows.
    pub fn set_filter(&mut self, filter: VendorsFilter) {
        self.filter = filter;
        self.apply_filter_and_sort();
    }

    /// Re-applies the active filter and sort order to the stored rows.
    pub fn refresh(&mut self) {
        self.apply_filter_and_sort();
    }

    /// Returns true if any column filter is active.
    pub const fn has_active_filter(&self) -> bool {
        self.filter.is_active()
    }

    /// Returns the empty-state message distinguishing empty database from zero filtered matches.
    pub fn empty_message(&self) -> &'static str {
        if self.rows.is_empty() && !self.all_rows.is_empty() {
            NO_MATCHING_RECORDS
        } else {
            "No vendors registered."
        }
    }

    /// Updates sort state when a column header is clicked and re-sorts the rows.
    pub fn click_header(&mut self, column: VendorsSortColumn) {
        if self.sort_column == column {
            self.sort_direction = self.sort_direction.toggle();
        } else {
            self.sort_column = column;
            self.sort_direction = SortDirection::Ascending;
        }
        self.sort_rows();
    }

    /// Sets the sort column and direction explicitly and re-sorts the rows.
    pub fn set_sort(&mut self, column: VendorsSortColumn, direction: SortDirection) {
        self.sort_column = column;
        self.sort_direction = direction;
        self.sort_rows();
    }

    /// Returns the currently sorted column.
    pub const fn sort_column(&self) -> VendorsSortColumn {
        self.sort_column
    }

    /// Returns the current sort direction.
    pub const fn sort_direction(&self) -> SortDirection {
        self.sort_direction
    }

    /// Returns the filtered and sorted rows.
    pub fn rows(&self) -> &[VendorRowData] {
        &self.rows
    }

    /// Returns column totals over the currently visible (filtered) rows, or `None` when empty.
    ///
    /// Amount due is deduplicated once per unique `person_id` because one vendor can have
    /// multiple booth rows.
    pub fn totals(&self) -> Option<VendorsTableTotals> {
        if self.rows.is_empty() {
            return None;
        }
        let booth_count = self.rows.len();
        let total_spaces: i128 = self.rows.iter().map(|r| i128::from(r.quantity)).sum();
        let mut seen_people = BTreeSet::new();
        let total_due_cents: i128 = self
            .rows
            .iter()
            .filter(|r| seen_people.insert(r.person_id))
            .map(|r| r.due_cents)
            .sum();
        Some(VendorsTableTotals {
            booth_count,
            total_spaces,
            total_due_cents,
            name_text: format!("Total ({booth_count})"),
            spaces_text: total_spaces.to_string(),
            amt_due_text: format_due_usd(total_due_cents),
            is_overpaid: total_due_cents < 0,
        })
    }

    fn apply_filter_and_sort(&mut self) {
        self.rows = self
            .all_rows
            .iter()
            .filter(|row| self.filter.matches(row))
            .cloned()
            .collect();
        self.sort_rows();
    }

    fn sort_rows(&mut self) {
        let column = self.sort_column;
        let direction = self.sort_direction;
        self.rows
            .sort_by(|a, b| compare_vendor_rows(column, direction, a, b));
    }
}

// ============================================================================
// Shirts table
// ============================================================================

/// Sortable columns displayed in the Shirts tab table in left-to-right order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TShirtsSortColumn {
    Name = 0,
    Phone = 1,
    S = 2,
    M = 3,
    L = 4,
    Xl = 5,
    Xxl = 6,
    Xxxl = 7,
    AmtDue = 8,
}

impl TShirtsSortColumn {
    /// All Shirts table columns in display order.
    pub const ALL: [Self; 9] = [
        Self::Name,
        Self::Phone,
        Self::S,
        Self::M,
        Self::L,
        Self::Xl,
        Self::Xxl,
        Self::Xxxl,
        Self::AmtDue,
    ];

    /// Converts a Slint column index (`0..=8`) to a `TShirtsSortColumn`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Name),
            1 => Some(Self::Phone),
            2 => Some(Self::S),
            3 => Some(Self::M),
            4 => Some(Self::L),
            5 => Some(Self::Xl),
            6 => Some(Self::Xxl),
            7 => Some(Self::Xxxl),
            8 => Some(Self::AmtDue),
            _ => None,
        }
    }

    /// Returns the zero-based column index used by Slint callbacks.
    pub const fn index(self) -> i32 {
        self as i32
    }

    /// Returns the column header label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Phone => "Phone",
            Self::S => "S",
            Self::M => "M",
            Self::L => "L",
            Self::Xl => "XL",
            Self::Xxl => "XXL",
            Self::Xxxl => "XXXL",
            Self::AmtDue => "Amt Due",
        }
    }

    /// Returns the descriptive hover tooltip for this column header.
    pub const fn tooltip(self) -> &'static str {
        match self {
            Self::Name => "Sort by person name (Last, First).",
            Self::Phone => "Sort by phone number.",
            Self::S => "Sort by size S shirt quantity.",
            Self::M => "Sort by size M shirt quantity.",
            Self::L => "Sort by size L shirt quantity.",
            Self::Xl => "Sort by size XL shirt quantity.",
            Self::Xxl => "Sort by size XXL shirt quantity.",
            Self::Xxxl => "Sort by size XXXL shirt quantity.",
            Self::AmtDue => "Sort by overall amount due.",
        }
    }

    /// Returns true if this column supports filtering.
    pub const fn is_filterable(self) -> bool {
        matches!(self, Self::Phone | Self::AmtDue)
    }
}

/// Formats a shirt quantity for table display (`"-"` for zero, digits otherwise).
pub fn format_shirt_quantity(quantity: i64) -> String {
    if quantity == 0 {
        "-".to_string()
    } else {
        quantity.to_string()
    }
}

/// Computed display and sort data for a single row in the Shirts table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TShirtRowData {
    pub person_id: i64,
    pub first_name: String,
    pub last_name: String,
    pub display_name: String,
    pub phone_text: String,
    pub quantities: [i64; 6],
    pub quantity_texts: [String; 6],
    pub due_cents: i128,
    pub due_text: String,
    pub is_overpaid: bool,
}

impl TShirtRowData {
    /// Builds one row for every person who has at least one shirt order.
    pub fn from_registrations(registrations: &[PersonRegistration]) -> Vec<Self> {
        registrations
            .iter()
            .filter(|reg| !reg.tshirt_orders.is_empty())
            .map(|reg| {
                let mut quantities = [0_i64; 6];
                for order in &reg.tshirt_orders {
                    if let Some(idx) = TShirtSize::ALL.iter().position(|&s| s == order.size) {
                        quantities[idx] = order.quantity;
                    }
                }
                let quantity_texts = std::array::from_fn(|i| format_shirt_quantity(quantities[i]));
                let due_cents =
                    i128::from(reg.fees_due_cents) - i128::from(reg.person.fees_paid_cents);
                let due_text = format_due_usd(due_cents);
                let is_overpaid = due_cents < 0;
                Self {
                    person_id: reg.person.id,
                    first_name: reg.person.first_name.clone(),
                    last_name: reg.person.last_name.clone(),
                    display_name: format!("{}, {}", reg.person.last_name, reg.person.first_name),
                    phone_text: format_optional_phone(reg.person.phone.as_deref()),
                    quantities,
                    quantity_texts,
                    due_cents,
                    due_text,
                    is_overpaid,
                }
            })
            .collect()
    }
}

fn compare_tshirt_rows(
    column: TShirtsSortColumn,
    direction: SortDirection,
    a: &TShirtRowData,
    b: &TShirtRowData,
) -> Ordering {
    let primary = match column {
        TShirtsSortColumn::Name => cmp_text_ci(&a.last_name, &b.last_name)
            .then_with(|| cmp_text_ci(&a.first_name, &b.first_name)),
        TShirtsSortColumn::Phone => cmp_text_ci(&a.phone_text, &b.phone_text),
        TShirtsSortColumn::S => a.quantities[0].cmp(&b.quantities[0]),
        TShirtsSortColumn::M => a.quantities[1].cmp(&b.quantities[1]),
        TShirtsSortColumn::L => a.quantities[2].cmp(&b.quantities[2]),
        TShirtsSortColumn::Xl => a.quantities[3].cmp(&b.quantities[3]),
        TShirtsSortColumn::Xxl => a.quantities[4].cmp(&b.quantities[4]),
        TShirtsSortColumn::Xxxl => a.quantities[5].cmp(&b.quantities[5]),
        TShirtsSortColumn::AmtDue => a.due_cents.cmp(&b.due_cents),
    };
    compare_direction(primary, direction).then_with(|| {
        compare_name_then_id(
            &a.last_name,
            &a.first_name,
            a.person_id,
            &b.last_name,
            &b.first_name,
            b.person_id,
        )
    })
}

/// Holds the current rows, filter state, and in-memory sort state for the T-Shirts tab table.
#[derive(Debug, Clone)]
pub struct TShirtsTableState {
    all_rows: Vec<TShirtRowData>,
    rows: Vec<TShirtRowData>,
    filter: TShirtsFilter,
    sort_column: TShirtsSortColumn,
    sort_direction: SortDirection,
}

impl Default for TShirtsTableState {
    fn default() -> Self {
        Self {
            all_rows: Vec::new(),
            rows: Vec::new(),
            filter: TShirtsFilter::default(),
            sort_column: TShirtsSortColumn::Name,
            sort_direction: SortDirection::Ascending,
        }
    }
}

impl TShirtsTableState {
    /// Clears rows, clears filters, and resets sorting to `Name` ascending.
    pub fn reset(&mut self) {
        self.all_rows.clear();
        self.rows.clear();
        self.filter.clear_all();
        self.sort_column = TShirtsSortColumn::Name;
        self.sort_direction = SortDirection::Ascending;
    }

    /// Replaces table rows, applies active filters, and sorts them with the current column and direction.
    pub fn set_rows(&mut self, rows: Vec<TShirtRowData>) {
        self.all_rows = rows;
        self.apply_filter_and_sort();
    }

    /// Returns the active filter state.
    pub const fn filter(&self) -> &TShirtsFilter {
        &self.filter
    }

    /// Returns a mutable reference to the filter state.
    pub fn filter_mut(&mut self) -> &mut TShirtsFilter {
        &mut self.filter
    }

    /// Replaces the active filter and refreshes filtered/sorted rows.
    pub fn set_filter(&mut self, filter: TShirtsFilter) {
        self.filter = filter;
        self.apply_filter_and_sort();
    }

    /// Re-applies the active filter and sort order to the stored rows.
    pub fn refresh(&mut self) {
        self.apply_filter_and_sort();
    }

    /// Returns true if any column filter is active.
    pub const fn has_active_filter(&self) -> bool {
        self.filter.is_active()
    }

    /// Returns the empty-state message distinguishing empty database from zero filtered matches.
    pub fn empty_message(&self) -> &'static str {
        if self.rows.is_empty() && !self.all_rows.is_empty() {
            NO_MATCHING_RECORDS
        } else {
            "No shirts ordered."
        }
    }

    /// Updates sort state when a column header is clicked and re-sorts the rows.
    pub fn click_header(&mut self, column: TShirtsSortColumn) {
        if self.sort_column == column {
            self.sort_direction = self.sort_direction.toggle();
        } else {
            self.sort_column = column;
            self.sort_direction = SortDirection::Ascending;
        }
        self.sort_rows();
    }

    /// Sets the sort column and direction explicitly and re-sorts the rows.
    pub fn set_sort(&mut self, column: TShirtsSortColumn, direction: SortDirection) {
        self.sort_column = column;
        self.sort_direction = direction;
        self.sort_rows();
    }

    /// Returns the currently sorted column.
    pub const fn sort_column(&self) -> TShirtsSortColumn {
        self.sort_column
    }

    /// Returns the current sort direction.
    pub const fn sort_direction(&self) -> SortDirection {
        self.sort_direction
    }

    /// Returns the filtered and sorted rows.
    pub fn rows(&self) -> &[TShirtRowData] {
        &self.rows
    }

    /// Returns column totals over the currently visible (filtered) rows, or `None` when empty.
    pub fn totals(&self) -> Option<TShirtsTableTotals> {
        if self.rows.is_empty() {
            return None;
        }
        let person_count = self.rows.len();
        let mut size_totals = [0_i128; 6];
        let mut total_due_cents: i128 = 0;
        for r in &self.rows {
            for (i, qty) in r.quantities.iter().enumerate() {
                size_totals[i] += i128::from(*qty);
            }
            total_due_cents += r.due_cents;
        }
        let size_texts = size_totals.map(|sum| {
            if sum == 0 {
                "-".to_string()
            } else {
                sum.to_string()
            }
        });
        Some(TShirtsTableTotals {
            person_count,
            size_totals,
            total_due_cents,
            name_text: format!("Total ({person_count})"),
            size_texts,
            amt_due_text: format_due_usd(total_due_cents),
            is_overpaid: total_due_cents < 0,
        })
    }

    fn apply_filter_and_sort(&mut self) {
        self.rows = self
            .all_rows
            .iter()
            .filter(|row| self.filter.matches(row))
            .cloned()
            .collect();
        self.sort_rows();
    }

    fn sort_rows(&mut self) {
        let column = self.sort_column;
        let direction = self.sort_direction;
        self.rows
            .sort_by(|a, b| compare_tshirt_rows(column, direction, a, b));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registration::{Person, TShirtOrder, Vehicle, VendorBooth};

    fn person(
        id: i64,
        first: &str,
        last: &str,
        member: bool,
        phone: Option<&str>,
        email: Option<&str>,
    ) -> Person {
        Person {
            id,
            first_name: first.to_string(),
            last_name: last.to_string(),
            street_address: "1 Main St".to_string(),
            city: "Town".to_string(),
            state: "IL".to_string(),
            zip: "60000".to_string(),
            phone: phone.map(str::to_string),
            email: email.map(str::to_string),
            is_club_member: member,
            fees_paid_cents: 0,
        }
    }

    fn sample_registrations() -> Vec<PersonRegistration> {
        vec![
            PersonRegistration {
                person: person(
                    1,
                    "Alice",
                    "smith",
                    true,
                    Some("5551112222"),
                    Some("alice@example.com"),
                ),
                vehicles: vec![Vehicle {
                    id: 10,
                    person_id: 1,
                    car_number: 1,
                    year: 1965,
                    make: "Ford".to_string(),
                    model: "Mustang".to_string(),
                    is_featured: true,
                }],
                vendor_booths: vec![],
                tshirt_orders: vec![],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: person(2, "Bob", "Adams", false, Some("5552223333"), None),
                vehicles: vec![
                    Vehicle {
                        id: 12,
                        person_id: 2,
                        car_number: 12,
                        year: 1970,
                        make: "Dodge".to_string(),
                        model: "Charger".to_string(),
                        is_featured: true,
                    },
                    Vehicle {
                        id: 11,
                        person_id: 2,
                        car_number: 2,
                        year: 1969,
                        make: "Chevy".to_string(),
                        model: "Camaro".to_string(),
                        is_featured: false,
                    },
                ],
                vendor_booths: vec![
                    VendorBooth {
                        id: 1,
                        person_id: 2,
                        quantity: 2,
                        company_name: Some("Bob's Parts".to_string()),
                        description: "Parts".to_string(),
                    },
                    VendorBooth {
                        id: 2,
                        person_id: 2,
                        quantity: 1,
                        company_name: None,
                        description: "Tools".to_string(),
                    },
                ],
                tshirt_orders: vec![
                    TShirtOrder {
                        person_id: 2,
                        size: TShirtSize::M,
                        quantity: 2,
                    },
                    TShirtOrder {
                        person_id: 2,
                        size: TShirtSize::L,
                        quantity: 1,
                    },
                ],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: person(3, "Carol", "Adams", true, None, Some("carol@example.com")),
                vehicles: vec![Vehicle {
                    id: 13,
                    person_id: 3,
                    car_number: 10,
                    year: 1957,
                    make: "Chevy".to_string(),
                    model: "Bel Air".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![],
                tshirt_orders: vec![
                    TShirtOrder {
                        person_id: 3,
                        size: TShirtSize::S,
                        quantity: 1,
                    },
                    TShirtOrder {
                        person_id: 3,
                        size: TShirtSize::XXXL,
                        quantity: 2,
                    },
                ],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: person(
                    4,
                    "Zack",
                    "Zebra",
                    false,
                    Some("5554445555"),
                    Some("zack@example.com"),
                ),
                vehicles: vec![],
                vendor_booths: vec![VendorBooth {
                    id: 3,
                    person_id: 4,
                    quantity: 10,
                    company_name: Some("Zack Co".to_string()),
                    description: "Apparel".to_string(),
                }],
                tshirt_orders: vec![
                    TShirtOrder {
                        person_id: 4,
                        size: TShirtSize::M,
                        quantity: 10,
                    },
                    TShirtOrder {
                        person_id: 4,
                        size: TShirtSize::XL,
                        quantity: 1,
                    },
                ],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: person(
                    5,
                    "Bob",
                    "Adams",
                    false,
                    Some("5555556666"),
                    Some("bob2@example.com"),
                ),
                vehicles: vec![],
                vendor_booths: vec![VendorBooth {
                    id: 4,
                    person_id: 5,
                    quantity: 1,
                    company_name: None,
                    description: "Memorabilia".to_string(),
                }],
                tshirt_orders: vec![],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
        ]
    }

    #[test]
    fn owners_filter_format_and_sort_numerically() {
        let regs = sample_registrations();
        let mut state = OwnersTableState::default();
        assert_eq!(state.sort_column(), OwnersSortColumn::Name);
        assert_eq!(state.sort_direction(), SortDirection::Ascending);
        state.set_rows(OwnerRowData::from_registrations(&regs));

        let ids: Vec<i64> = state.rows().iter().map(|r| r.person_id).collect();
        assert_eq!(ids, vec![2, 3, 1]);
        // Out-of-order vehicle inputs [12, 2] sorted ascending into "2, 12".
        assert_eq!(state.rows()[0].vehicle_numbers_text, "2, 12");
        assert_eq!(state.rows()[0].phone_text, "555-222-3333");
        assert_eq!(state.rows()[0].email_text, "");
        assert_eq!(state.rows()[1].phone_text, "");
        assert_eq!(state.rows()[1].email_text, "carol@example.com");

        state.click_header(OwnersSortColumn::VehicleNumbers);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.person_id).collect();
        assert_eq!(ids, vec![1, 2, 3]);

        state.click_header(OwnersSortColumn::VehicleNumbers);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.person_id).collect();
        assert_eq!(ids, vec![3, 2, 1]);

        state.click_header(OwnersSortColumn::Member);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.person_id).collect();
        assert_eq!(ids, vec![3, 1, 2]);

        state.click_header(OwnersSortColumn::Email);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.person_id).collect();
        assert_eq!(ids, vec![2, 1, 3]);

        state.click_header(OwnersSortColumn::Phone);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.person_id).collect();
        assert_eq!(ids, vec![3, 1, 2]);

        state.reset();
        assert!(state.rows().is_empty());
        assert_eq!(state.sort_column(), OwnersSortColumn::Name);
        assert_eq!(state.sort_direction(), SortDirection::Ascending);
    }

    #[test]
    fn vehicles_flatten_and_sort_all_columns() {
        let regs = sample_registrations();
        let mut state = VehiclesTableState::default();
        assert_eq!(state.sort_column(), VehiclesSortColumn::CarNumber);
        state.set_rows(VehicleRowData::from_registrations(&regs));

        let nums: Vec<i64> = state.rows().iter().map(|r| r.car_number).collect();
        assert_eq!(nums, vec![1, 2, 10, 12]);

        state.click_header(VehiclesSortColumn::CarNumber);
        let nums: Vec<i64> = state.rows().iter().map(|r| r.car_number).collect();
        assert_eq!(nums, vec![12, 10, 2, 1]);

        state.click_header(VehiclesSortColumn::Featured);
        let nums: Vec<i64> = state.rows().iter().map(|r| r.car_number).collect();
        assert_eq!(nums, vec![1, 12, 2, 10]);

        state.click_header(VehiclesSortColumn::Year);
        let nums: Vec<i64> = state.rows().iter().map(|r| r.car_number).collect();
        assert_eq!(nums, vec![10, 1, 2, 12]);

        state.click_header(VehiclesSortColumn::Make);
        let nums: Vec<i64> = state.rows().iter().map(|r| r.car_number).collect();
        assert_eq!(nums, vec![2, 10, 12, 1]);

        state.click_header(VehiclesSortColumn::Model);
        let nums: Vec<i64> = state.rows().iter().map(|r| r.car_number).collect();
        assert_eq!(nums, vec![10, 2, 12, 1]);

        state.click_header(VehiclesSortColumn::Name);
        let nums: Vec<i64> = state.rows().iter().map(|r| r.car_number).collect();
        assert_eq!(nums, vec![2, 12, 10, 1]);

        state.click_header(VehiclesSortColumn::Member);
        let nums: Vec<i64> = state.rows().iter().map(|r| r.car_number).collect();
        assert_eq!(nums, vec![1, 10, 2, 12]);

        state.click_header(VehiclesSortColumn::Phone);
        let nums: Vec<i64> = state.rows().iter().map(|r| r.car_number).collect();
        assert_eq!(nums, vec![10, 1, 2, 12]);

        state.reset();
        assert!(state.rows().is_empty());
        assert_eq!(state.sort_column(), VehiclesSortColumn::CarNumber);
        assert_eq!(state.sort_direction(), SortDirection::Ascending);
    }

    #[test]
    fn vendors_repeat_per_booth_and_sort_all_columns() {
        let regs = sample_registrations();
        let mut state = VendorsTableState::default();
        assert_eq!(state.sort_column(), VendorsSortColumn::Name);
        state.set_rows(VendorRowData::from_registrations(&regs));

        let ids: Vec<i64> = state.rows().iter().map(|r| r.booth_id).collect();
        assert_eq!(ids, vec![1, 2, 4, 3]);
        assert_eq!(state.rows()[0].display_name, "Adams, Bob");
        assert_eq!(state.rows()[1].display_name, "Adams, Bob");
        assert_eq!(state.rows()[1].company_text, "");

        state.click_header(VendorsSortColumn::Company);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.booth_id).collect();
        assert_eq!(ids, vec![2, 4, 1, 3]);

        state.click_header(VendorsSortColumn::Phone);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.booth_id).collect();
        assert_eq!(ids, vec![1, 2, 3, 4]);

        state.click_header(VendorsSortColumn::Spaces);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.booth_id).collect();
        assert_eq!(ids, vec![2, 4, 1, 3]);

        state.click_header(VendorsSortColumn::Spaces);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.booth_id).collect();
        assert_eq!(ids, vec![3, 1, 2, 4]);

        state.click_header(VendorsSortColumn::Description);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.booth_id).collect();
        assert_eq!(ids, vec![3, 4, 1, 2]);

        state.reset();
        assert!(state.rows().is_empty());
        assert_eq!(state.sort_column(), VendorsSortColumn::Name);
        assert_eq!(state.sort_direction(), SortDirection::Ascending);
    }

    #[test]
    fn tshirts_format_dashes_and_sort_numerically() {
        let regs = sample_registrations();
        let mut state = TShirtsTableState::default();
        assert_eq!(state.sort_column(), TShirtsSortColumn::Name);
        state.set_rows(TShirtRowData::from_registrations(&regs));

        let ids: Vec<i64> = state.rows().iter().map(|r| r.person_id).collect();
        assert_eq!(ids, vec![2, 3, 4]);
        assert_eq!(
            state.rows()[0].quantity_texts,
            ["-", "2", "1", "-", "-", "-"]
        );
        assert_eq!(state.rows()[1].phone_text, "");
        assert_eq!(
            state.rows()[1].quantity_texts,
            ["1", "-", "-", "-", "-", "2"]
        );
        assert_eq!(
            state.rows()[2].quantity_texts,
            ["-", "10", "-", "1", "-", "-"]
        );

        state.click_header(TShirtsSortColumn::M);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.person_id).collect();
        assert_eq!(ids, vec![3, 2, 4]);

        state.click_header(TShirtsSortColumn::M);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.person_id).collect();
        assert_eq!(ids, vec![4, 2, 3]);

        state.click_header(TShirtsSortColumn::S);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.person_id).collect();
        assert_eq!(ids, vec![2, 4, 3]);

        state.click_header(TShirtsSortColumn::Xxxl);
        let ids: Vec<i64> = state.rows().iter().map(|r| r.person_id).collect();
        assert_eq!(ids, vec![2, 4, 3]);

        state.reset();
        assert!(state.rows().is_empty());
        assert_eq!(state.sort_column(), TShirtsSortColumn::Name);
        assert_eq!(state.sort_direction(), SortDirection::Ascending);
    }

    #[test]
    fn column_lookups_and_tooltips_are_complete() {
        for (i, c) in OwnersSortColumn::ALL.into_iter().enumerate() {
            assert_eq!(OwnersSortColumn::from_index(i as i32), Some(c));
            assert!(!c.tooltip().trim().is_empty());
        }
        assert_eq!(OwnersSortColumn::from_index(6), None);

        for (i, c) in VehiclesSortColumn::ALL.into_iter().enumerate() {
            assert_eq!(VehiclesSortColumn::from_index(i as i32), Some(c));
            assert!(!c.tooltip().trim().is_empty());
        }
        assert_eq!(VehiclesSortColumn::from_index(8), None);

        for (i, c) in VendorsSortColumn::ALL.into_iter().enumerate() {
            assert_eq!(VendorsSortColumn::from_index(i as i32), Some(c));
            assert!(!c.tooltip().trim().is_empty());
        }
        assert_eq!(VendorsSortColumn::from_index(6), None);

        for (i, c) in TShirtsSortColumn::ALL.into_iter().enumerate() {
            assert_eq!(TShirtsSortColumn::from_index(i as i32), Some(c));
            assert!(!c.tooltip().trim().is_empty());
        }
        assert_eq!(TShirtsSortColumn::from_index(9), None);
    }

    #[test]
    fn sanitize_and_parse_year_bounds() {
        assert_eq!(sanitize_year_input("196a5- "), "1965");
        assert_eq!(sanitize_year_input("abc"), "");
        assert_eq!(parse_year_bound("196a5"), Some(1965));
        assert_eq!(parse_year_bound(""), None);
        assert_eq!(parse_year_bound("xyz"), None);
    }

    #[test]
    fn owners_filtering_and_summary() {
        let regs = sample_registrations();
        let mut state = OwnersTableState::default();
        state.set_rows(OwnerRowData::from_registrations(&regs));
        assert_eq!(state.filter().summary_text(), None);
        assert_eq!(state.empty_message(), "No owners registered.");

        state.filter_mut().member = YesNoFilter::Yes;
        state.refresh();
        assert_eq!(
            state.rows().iter().map(|r| r.person_id).collect::<Vec<_>>(),
            vec![3, 1]
        );
        assert_eq!(
            state.filter().summary_text().as_deref(),
            Some("Filter applied \u{2013} Member: Yes")
        );

        state.filter_mut().phone = YesNoFilter::No;
        state.refresh();
        assert_eq!(
            state.rows().iter().map(|r| r.person_id).collect::<Vec<_>>(),
            vec![3]
        );
        assert_eq!(
            state.filter().summary_text().as_deref(),
            Some("Filter applied \u{2013} Member: Yes; Phone: No")
        );

        state.filter_mut().email = YesNoFilter::No;
        state.refresh();
        assert!(state.rows().is_empty());
        assert_eq!(state.empty_message(), NO_MATCHING_RECORDS);

        state.reset();
        assert!(!state.has_active_filter());
        assert_eq!(state.empty_message(), "No owners registered.");
    }

    #[test]
    fn vehicles_make_model_year_pruning_and_summary() {
        let regs = sample_registrations();
        let mut state = VehiclesTableState::default();
        state.set_rows(VehicleRowData::from_registrations(&regs));
        assert_eq!(state.available_makes(), vec!["Chevy", "Dodge", "Ford"]);
        assert_eq!(
            state.available_models(),
            vec!["Bel Air", "Camaro", "Charger", "Mustang"]
        );

        state.filter_mut().make.set_selected("Ford", true);
        state.filter_mut().make.set_selected("Chevy", true);
        state.filter_mut().year = YearRangeFilter {
            min: Some(1965),
            max: Some(1969),
        };
        state.refresh();
        assert_eq!(
            state
                .rows()
                .iter()
                .map(|r| r.car_number)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert_eq!(
            state.filter().summary_text().as_deref(),
            Some("Filter applied \u{2013} Year: 1965\u{2013}1969; Make: Chevy, Ford")
        );

        // Inverted year range yields 0 matches without erroring.
        state.filter_mut().year = YearRangeFilter {
            min: Some(1980),
            max: Some(1960),
        };
        state.refresh();
        assert!(state.rows().is_empty());
        assert_eq!(state.empty_message(), NO_MATCHING_RECORDS);

        // Removing Ford prunes stale selection while keeping Chevy.
        let without_ford: Vec<_> = VehicleRowData::from_registrations(&regs)
            .into_iter()
            .filter(|r| r.make != "Ford")
            .collect();
        state.filter_mut().year.clear();
        state.set_rows(without_ford);
        assert_eq!(state.filter().make.selected_sorted(), vec!["Chevy"]);
        assert_eq!(
            state
                .rows()
                .iter()
                .map(|r| r.car_number)
                .collect::<Vec<_>>(),
            vec![2, 10]
        );
    }

    #[test]
    fn tshirts_amt_due_and_vendors_phone_filtering() {
        let mut regs = sample_registrations();
        regs[1].fees_due_cents = 5000; // Bob owes $50
        regs[2].person.fees_paid_cents = 2000; // Carol needs refund ($20)
        // Zack (id 4) owes $0

        let mut shirts = TShirtsTableState::default();
        shirts.set_rows(TShirtRowData::from_registrations(&regs));
        shirts.filter_mut().amt_due = AmtDueFilter::OwesMoney;
        shirts.refresh();
        assert_eq!(
            shirts
                .rows()
                .iter()
                .map(|r| r.person_id)
                .collect::<Vec<_>>(),
            vec![2]
        );
        assert_eq!(
            shirts.filter().summary_text().as_deref(),
            Some("Filter applied \u{2013} Amt Due: Owes money")
        );

        shirts.filter_mut().amt_due = AmtDueFilter::NeedsRefund;
        shirts.refresh();
        assert_eq!(
            shirts
                .rows()
                .iter()
                .map(|r| r.person_id)
                .collect::<Vec<_>>(),
            vec![3]
        );
        assert_eq!(
            shirts.filter().summary_text().as_deref(),
            Some("Filter applied \u{2013} Amt Due: Needs refund")
        );

        let mut owners = OwnersTableState::default();
        owners.set_rows(OwnerRowData::from_registrations(&regs));
        owners.filter_mut().amt_due = AmtDueFilter::OwesMoney;
        owners.refresh();
        assert_eq!(
            owners
                .rows()
                .iter()
                .map(|r| r.person_id)
                .collect::<Vec<_>>(),
            vec![2]
        );
        owners.filter_mut().amt_due = AmtDueFilter::NeedsRefund;
        owners.refresh();
        assert_eq!(
            owners
                .rows()
                .iter()
                .map(|r| r.person_id)
                .collect::<Vec<_>>(),
            vec![3]
        );

        let mut vendors = VendorsTableState::default();
        vendors.set_rows(VendorRowData::from_registrations(&regs));
        vendors.filter_mut().amt_due = AmtDueFilter::OwesMoney;
        vendors.refresh();
        assert_eq!(
            vendors
                .rows()
                .iter()
                .map(|r| r.booth_id)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
        vendors.filter_mut().amt_due = AmtDueFilter::NeedsRefund;
        vendors.refresh();
        assert!(vendors.rows().is_empty());
        assert_eq!(vendors.empty_message(), NO_MATCHING_RECORDS);
        vendors.filter_mut().amt_due = AmtDueFilter::All;
        vendors.filter_mut().phone = YesNoFilter::No;
        vendors.refresh();
        assert!(vendors.rows().is_empty());
        assert_eq!(vendors.empty_message(), NO_MATCHING_RECORDS);
    }

    #[test]
    fn text_columns_sort_unicode_case_insensitively_across_all_view_tables() {
        let regs = vec![
            PersonRegistration {
                person: person(6, "Zoe", "françois", false, None, Some("zoe@example.com")),
                vehicles: vec![Vehicle {
                    id: 60,
                    person_id: 6,
                    car_number: 6,
                    year: 1970,
                    make: "ford".to_string(),
                    model: "mustang".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![VendorBooth {
                    id: 600,
                    person_id: 6,
                    quantity: 1,
                    company_name: Some("zeta".to_string()),
                    description: "wraps".to_string(),
                }],
                tshirt_orders: vec![TShirtOrder {
                    person_id: 6,
                    size: TShirtSize::M,
                    quantity: 1,
                }],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: person(3, "bob", "Adams", false, None, Some("Bob@example.com")),
                vehicles: vec![Vehicle {
                    id: 30,
                    person_id: 3,
                    car_number: 3,
                    year: 1970,
                    make: "CHEVY".to_string(),
                    model: "CAMARO".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![VendorBooth {
                    id: 300,
                    person_id: 3,
                    quantity: 1,
                    company_name: Some("Alpha".to_string()),
                    description: "parts".to_string(),
                }],
                tshirt_orders: vec![TShirtOrder {
                    person_id: 3,
                    size: TShirtSize::M,
                    quantity: 1,
                }],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: person(5, "zack", "élodie", false, None, Some("école@example.com")),
                vehicles: vec![Vehicle {
                    id: 50,
                    person_id: 5,
                    car_number: 5,
                    year: 1970,
                    make: "Élan".to_string(),
                    model: "épice".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![VendorBooth {
                    id: 500,
                    person_id: 5,
                    quantity: 1,
                    company_name: Some("écho".to_string()),
                    description: "Édition".to_string(),
                }],
                tshirt_orders: vec![TShirtOrder {
                    person_id: 5,
                    size: TShirtSize::M,
                    quantity: 1,
                }],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: person(2, "Bob", "Adams", false, None, Some("alpha@example.com")),
                vehicles: vec![Vehicle {
                    id: 20,
                    person_id: 2,
                    car_number: 2,
                    year: 1970,
                    make: "chevy".to_string(),
                    model: "bel air".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![VendorBooth {
                    id: 200,
                    person_id: 2,
                    quantity: 1,
                    company_name: Some("alpha".to_string()),
                    description: "Parts".to_string(),
                }],
                tshirt_orders: vec![TShirtOrder {
                    person_id: 2,
                    size: TShirtSize::M,
                    quantity: 1,
                }],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: person(1, "Alice", "adams", false, None, Some("Émile@example.com")),
                vehicles: vec![Vehicle {
                    id: 10,
                    person_id: 1,
                    car_number: 1,
                    year: 1970,
                    make: "audi".to_string(),
                    model: "élan".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![VendorBooth {
                    id: 100,
                    person_id: 1,
                    quantity: 1,
                    company_name: Some("Élite".to_string()),
                    description: "audio".to_string(),
                }],
                tshirt_orders: vec![TShirtOrder {
                    person_id: 1,
                    size: TShirtSize::M,
                    quantity: 1,
                }],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: person(
                    4,
                    "Anna",
                    "Élodie",
                    false,
                    None,
                    Some("charlie@example.com"),
                ),
                vehicles: vec![Vehicle {
                    id: 40,
                    person_id: 4,
                    car_number: 4,
                    year: 1970,
                    make: "Dodge".to_string(),
                    model: "charger".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![VendorBooth {
                    id: 400,
                    person_id: 4,
                    quantity: 1,
                    company_name: Some("beta".to_string()),
                    description: "decals".to_string(),
                }],
                tshirt_orders: vec![TShirtOrder {
                    person_id: 4,
                    size: TShirtSize::M,
                    quantity: 1,
                }],
                fees_due_cents: 0,
                refund_due_cents: 0,
            },
        ];

        let mut owners = OwnersTableState::default();
        owners.set_rows(OwnerRowData::from_registrations(&regs));
        assert_eq!(
            owners
                .rows()
                .iter()
                .map(|r| r.person_id)
                .collect::<Vec<_>>(),
            vec![1, 2, 3, 6, 4, 5]
        );
        owners.click_header(OwnersSortColumn::Email);
        assert_eq!(
            owners
                .rows()
                .iter()
                .map(|r| r.person_id)
                .collect::<Vec<_>>(),
            vec![2, 3, 4, 6, 5, 1]
        );

        let mut vehicles = VehiclesTableState::default();
        vehicles.set_rows(VehicleRowData::from_registrations(&regs));
        vehicles.click_header(VehiclesSortColumn::Name);
        assert_eq!(
            vehicles
                .rows()
                .iter()
                .map(|r| r.car_number)
                .collect::<Vec<_>>(),
            vec![1, 2, 3, 6, 4, 5]
        );
        vehicles.click_header(VehiclesSortColumn::Make);
        assert_eq!(
            vehicles
                .rows()
                .iter()
                .map(|r| r.car_number)
                .collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 6, 5]
        );
        vehicles.click_header(VehiclesSortColumn::Model);
        assert_eq!(
            vehicles
                .rows()
                .iter()
                .map(|r| r.car_number)
                .collect::<Vec<_>>(),
            vec![2, 3, 4, 6, 1, 5]
        );

        let mut vendors = VendorsTableState::default();
        vendors.set_rows(VendorRowData::from_registrations(&regs));
        assert_eq!(
            vendors
                .rows()
                .iter()
                .map(|r| r.booth_id)
                .collect::<Vec<_>>(),
            vec![100, 200, 300, 600, 400, 500]
        );
        vendors.click_header(VendorsSortColumn::Company);
        assert_eq!(
            vendors
                .rows()
                .iter()
                .map(|r| r.booth_id)
                .collect::<Vec<_>>(),
            vec![200, 300, 400, 600, 500, 100]
        );
        vendors.click_header(VendorsSortColumn::Description);
        assert_eq!(
            vendors
                .rows()
                .iter()
                .map(|r| r.booth_id)
                .collect::<Vec<_>>(),
            vec![100, 400, 200, 300, 600, 500]
        );

        let mut shirts = TShirtsTableState::default();
        shirts.set_rows(TShirtRowData::from_registrations(&regs));
        assert_eq!(
            shirts
                .rows()
                .iter()
                .map(|r| r.person_id)
                .collect::<Vec<_>>(),
            vec![1, 2, 3, 6, 4, 5]
        );

        // cmp_alpha_ci sorts Unicode case-insensitively and breaks case-only ties deterministically.
        assert_eq!(cmp_alpha_ci("élan", "Élan"), Ordering::Greater);
        assert_eq!(cmp_alpha_ci("ford", "Élan"), Ordering::Less);
    }

    #[test]
    fn totals_handle_empty_single_dedup_overpaid_and_filters() {
        let mut owners = OwnersTableState::default();
        assert!(owners.totals().is_none());

        let mut vehicles = VehiclesTableState::default();
        assert!(vehicles.totals().is_none());

        let mut vendors = VendorsTableState::default();
        assert!(vendors.totals().is_none());

        let mut shirts = TShirtsTableState::default();
        assert!(shirts.totals().is_none());

        owners.set_rows(vec![
            OwnerRowData {
                person_id: 1,
                first_name: "Alice".to_string(),
                last_name: "Adams".to_string(),
                display_name: "Adams, Alice".to_string(),
                is_club_member: true,
                phone_text: "555-111-2222".to_string(),
                email_text: "a@example.com".to_string(),
                car_numbers: vec![1],
                vehicle_numbers_text: "1".to_string(),
                due_cents: -1500,
                due_text: "($15)".to_string(),
                is_overpaid: true,
            },
            OwnerRowData {
                person_id: 2,
                first_name: "Bob".to_string(),
                last_name: "Brown".to_string(),
                display_name: "Brown, Bob".to_string(),
                is_club_member: false,
                phone_text: String::new(),
                email_text: String::new(),
                car_numbers: vec![2, 3],
                vehicle_numbers_text: "2, 3".to_string(),
                due_cents: 500,
                due_text: "$5".to_string(),
                is_overpaid: false,
            },
        ]);
        let ot = owners.totals().expect("owners totals");
        assert_eq!(
            ot.to_report_cells(),
            vec!["Total (2)", "1", "", "", "3 vehicles", "($10)"]
        );
        assert!(ot.is_overpaid);

        let of = OwnersFilter {
            member: YesNoFilter::Yes,
            ..Default::default()
        };
        owners.set_filter(of);
        let ot_f = owners.totals().expect("filtered owners totals");
        assert_eq!(
            ot_f.to_report_cells(),
            vec!["Total (1)", "1", "", "", "1 vehicle", "($15)"]
        );

        let of_empty = OwnersFilter {
            member: YesNoFilter::Yes,
            phone: YesNoFilter::No,
            ..Default::default()
        };
        owners.set_filter(of_empty);
        assert!(owners.totals().is_none());

        vehicles.set_rows(vec![
            VehicleRowData {
                vehicle_id: 1,
                person_id: 1,
                first_name: "Alice".to_string(),
                last_name: "Adams".to_string(),
                car_number: 1,
                year: 1965,
                make: "Ford".to_string(),
                model: "Mustang".to_string(),
                display_name: "Adams, Alice".to_string(),
                is_featured: true,
                is_club_member: true,
                phone_text: String::new(),
            },
            VehicleRowData {
                vehicle_id: 2,
                person_id: 2,
                first_name: "Bob".to_string(),
                last_name: "Brown".to_string(),
                car_number: 2,
                year: 1970,
                make: "Chevy".to_string(),
                model: "Camaro".to_string(),
                display_name: "Brown, Bob".to_string(),
                is_featured: false,
                is_club_member: true,
                phone_text: String::new(),
            },
        ]);
        let vt = vehicles.totals().expect("vehicles totals");
        assert_eq!(
            vt.to_report_cells(),
            vec!["Total", "", "2 vehicles", "", "", "1", "2", ""]
        );
        let vf = VehiclesFilter {
            featured: YesNoFilter::Yes,
            ..Default::default()
        };
        vehicles.set_filter(vf);
        assert_eq!(
            vehicles
                .totals()
                .expect("filtered vehicles")
                .to_report_cells(),
            vec!["Total", "", "1 vehicle", "", "", "1", "1", ""]
        );

        vendors.set_rows(vec![
            VendorRowData {
                booth_id: 1,
                person_id: 7,
                first_name: "V".to_string(),
                last_name: "One".to_string(),
                display_name: "One, V".to_string(),
                company_text: "C".to_string(),
                phone_text: String::new(),
                quantity: 2,
                description: "D1".to_string(),
                due_cents: 17000,
                due_text: "$170".to_string(),
                is_overpaid: false,
            },
            VendorRowData {
                booth_id: 2,
                person_id: 7,
                first_name: "V".to_string(),
                last_name: "One".to_string(),
                display_name: "One, V".to_string(),
                company_text: String::new(),
                phone_text: String::new(),
                quantity: 3,
                description: "D2".to_string(),
                due_cents: 17000,
                due_text: "$170".to_string(),
                is_overpaid: false,
            },
        ]);
        let vnt = vendors.totals().expect("vendors totals");
        assert_eq!(
            vnt.to_report_cells(),
            vec!["Total (2)", "", "", "5", "", "$170"]
        );
        assert!(!vnt.is_overpaid);

        shirts.set_rows(vec![TShirtRowData {
            person_id: 1,
            first_name: "S".to_string(),
            last_name: "One".to_string(),
            display_name: "One, S".to_string(),
            phone_text: String::new(),
            quantities: [1, 0, 2, 0, 0, 3],
            quantity_texts: [
                "1".to_string(),
                "-".to_string(),
                "2".to_string(),
                "-".to_string(),
                "-".to_string(),
                "3".to_string(),
            ],
            due_cents: -500,
            due_text: "($5)".to_string(),
            is_overpaid: true,
        }]);
        let st = shirts.totals().expect("shirts totals");
        assert_eq!(
            st.to_report_cells(),
            vec!["Total (1)", "", "1", "-", "2", "-", "-", "3", "($5)"]
        );
        assert!(st.is_overpaid);
    }
}
