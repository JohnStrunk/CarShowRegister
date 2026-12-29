//! Pure view-model state, formatting, filtering, and sorting logic for the
//! Owners, Vehicles, Vendors, and Shirts view tabs.

use std::cmp::Ordering;

use crate::people_table::{SortDirection, format_due_usd};
use crate::person_form::format_phone_dashes;
use crate::registration::{PersonRegistration, TShirtSize};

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
    a_last
        .cmp(b_last)
        .then_with(|| a_first.cmp(b_first))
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
}

impl OwnersSortColumn {
    /// All Owners table columns in display order.
    pub const ALL: [Self; 5] = [
        Self::Name,
        Self::Member,
        Self::Phone,
        Self::Email,
        Self::VehicleNumbers,
    ];

    /// Converts a Slint column index (`0..=4`) to an `OwnersSortColumn`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Name),
            1 => Some(Self::Member),
            2 => Some(Self::Phone),
            3 => Some(Self::Email),
            4 => Some(Self::VehicleNumbers),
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
        }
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
        OwnersSortColumn::Name => a
            .last_name
            .cmp(&b.last_name)
            .then_with(|| a.first_name.cmp(&b.first_name)),
        // Club members appear first on ascending sort.
        OwnersSortColumn::Member => b.is_club_member.cmp(&a.is_club_member),
        OwnersSortColumn::Phone => a.phone_text.cmp(&b.phone_text),
        OwnersSortColumn::Email => a.email_text.cmp(&b.email_text),
        OwnersSortColumn::VehicleNumbers => a.car_numbers.cmp(&b.car_numbers),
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

/// Holds the current rows and in-memory sort state for the Owners tab table.
#[derive(Debug, Clone)]
pub struct OwnersTableState {
    rows: Vec<OwnerRowData>,
    sort_column: OwnersSortColumn,
    sort_direction: SortDirection,
}

impl Default for OwnersTableState {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            sort_column: OwnersSortColumn::Name,
            sort_direction: SortDirection::Ascending,
        }
    }
}

impl OwnersTableState {
    /// Clears rows and resets sorting to `Name` ascending.
    pub fn reset(&mut self) {
        self.rows.clear();
        self.sort_column = OwnersSortColumn::Name;
        self.sort_direction = SortDirection::Ascending;
    }

    /// Replaces table rows and sorts them with the current column and direction.
    pub fn set_rows(&mut self, rows: Vec<OwnerRowData>) {
        self.rows = rows;
        self.sort_rows();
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

    /// Returns the sorted rows.
    pub fn rows(&self) -> &[OwnerRowData] {
        &self.rows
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
        VehiclesSortColumn::Make => a.make.cmp(&b.make),
        VehiclesSortColumn::Model => a.model.cmp(&b.model),
        VehiclesSortColumn::Name => a
            .last_name
            .cmp(&b.last_name)
            .then_with(|| a.first_name.cmp(&b.first_name)),
        // Club members appear first on ascending sort.
        VehiclesSortColumn::Member => b.is_club_member.cmp(&a.is_club_member),
        VehiclesSortColumn::Phone => a.phone_text.cmp(&b.phone_text),
    };
    compare_direction(primary, direction)
        .then_with(|| a.car_number.cmp(&b.car_number))
        .then_with(|| a.vehicle_id.cmp(&b.vehicle_id))
}

/// Holds the current rows and in-memory sort state for the Vehicles tab table.
#[derive(Debug, Clone)]
pub struct VehiclesTableState {
    rows: Vec<VehicleRowData>,
    sort_column: VehiclesSortColumn,
    sort_direction: SortDirection,
}

impl Default for VehiclesTableState {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            sort_column: VehiclesSortColumn::CarNumber,
            sort_direction: SortDirection::Ascending,
        }
    }
}

impl VehiclesTableState {
    /// Clears rows and resets sorting to `Car Number` ascending.
    pub fn reset(&mut self) {
        self.rows.clear();
        self.sort_column = VehiclesSortColumn::CarNumber;
        self.sort_direction = SortDirection::Ascending;
    }

    /// Replaces table rows and sorts them with the current column and direction.
    pub fn set_rows(&mut self, rows: Vec<VehicleRowData>) {
        self.rows = rows;
        self.sort_rows();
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

    /// Returns the sorted rows.
    pub fn rows(&self) -> &[VehicleRowData] {
        &self.rows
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
}

impl VendorsSortColumn {
    /// All Vendors table columns in display order.
    pub const ALL: [Self; 5] = [
        Self::Name,
        Self::Company,
        Self::Phone,
        Self::Spaces,
        Self::Description,
    ];

    /// Converts a Slint column index (`0..=4`) to a `VendorsSortColumn`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Name),
            1 => Some(Self::Company),
            2 => Some(Self::Phone),
            3 => Some(Self::Spaces),
            4 => Some(Self::Description),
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
        }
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
}

impl VendorRowData {
    /// Builds one vendor row for every vendor booth record across all people.
    pub fn from_registrations(registrations: &[PersonRegistration]) -> Vec<Self> {
        let mut rows = Vec::new();
        for reg in registrations {
            let display_name = format!("{}, {}", reg.person.last_name, reg.person.first_name);
            let phone_text = format_optional_phone(reg.person.phone.as_deref());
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
        VendorsSortColumn::Name => a
            .last_name
            .cmp(&b.last_name)
            .then_with(|| a.first_name.cmp(&b.first_name)),
        VendorsSortColumn::Company => a.company_text.cmp(&b.company_text),
        VendorsSortColumn::Phone => a.phone_text.cmp(&b.phone_text),
        VendorsSortColumn::Spaces => a.quantity.cmp(&b.quantity),
        VendorsSortColumn::Description => a.description.cmp(&b.description),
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

/// Holds the current rows and in-memory sort state for the Vendors tab table.
#[derive(Debug, Clone)]
pub struct VendorsTableState {
    rows: Vec<VendorRowData>,
    sort_column: VendorsSortColumn,
    sort_direction: SortDirection,
}

impl Default for VendorsTableState {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            sort_column: VendorsSortColumn::Name,
            sort_direction: SortDirection::Ascending,
        }
    }
}

impl VendorsTableState {
    /// Clears rows and resets sorting to `Name` ascending.
    pub fn reset(&mut self) {
        self.rows.clear();
        self.sort_column = VendorsSortColumn::Name;
        self.sort_direction = SortDirection::Ascending;
    }

    /// Replaces table rows and sorts them with the current column and direction.
    pub fn set_rows(&mut self, rows: Vec<VendorRowData>) {
        self.rows = rows;
        self.sort_rows();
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

    /// Returns the sorted rows.
    pub fn rows(&self) -> &[VendorRowData] {
        &self.rows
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
        TShirtsSortColumn::Name => a
            .last_name
            .cmp(&b.last_name)
            .then_with(|| a.first_name.cmp(&b.first_name)),
        TShirtsSortColumn::Phone => a.phone_text.cmp(&b.phone_text),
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

/// Holds the current rows and in-memory sort state for the T-Shirts tab table.
#[derive(Debug, Clone)]
pub struct TShirtsTableState {
    rows: Vec<TShirtRowData>,
    sort_column: TShirtsSortColumn,
    sort_direction: SortDirection,
}

impl Default for TShirtsTableState {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            sort_column: TShirtsSortColumn::Name,
            sort_direction: SortDirection::Ascending,
        }
    }
}

impl TShirtsTableState {
    /// Clears rows and resets sorting to `Name` ascending.
    pub fn reset(&mut self) {
        self.rows.clear();
        self.sort_column = TShirtsSortColumn::Name;
        self.sort_direction = SortDirection::Ascending;
    }

    /// Replaces table rows and sorts them with the current column and direction.
    pub fn set_rows(&mut self, rows: Vec<TShirtRowData>) {
        self.rows = rows;
        self.sort_rows();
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

    /// Returns the sorted rows.
    pub fn rows(&self) -> &[TShirtRowData] {
        &self.rows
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
        assert_eq!(OwnersSortColumn::from_index(5), None);

        for (i, c) in VehiclesSortColumn::ALL.into_iter().enumerate() {
            assert_eq!(VehiclesSortColumn::from_index(i as i32), Some(c));
            assert!(!c.tooltip().trim().is_empty());
        }
        assert_eq!(VehiclesSortColumn::from_index(8), None);

        for (i, c) in VendorsSortColumn::ALL.into_iter().enumerate() {
            assert_eq!(VendorsSortColumn::from_index(i as i32), Some(c));
            assert!(!c.tooltip().trim().is_empty());
        }
        assert_eq!(VendorsSortColumn::from_index(5), None);

        for (i, c) in TShirtsSortColumn::ALL.into_iter().enumerate() {
            assert_eq!(TShirtsSortColumn::from_index(i as i32), Some(c));
            assert!(!c.tooltip().trim().is_empty());
        }
        assert_eq!(TShirtsSortColumn::from_index(9), None);
    }
}
