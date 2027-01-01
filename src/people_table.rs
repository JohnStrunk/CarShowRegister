//! Pure view-model state, USD formatting, and sorting logic for the People tab table.

use std::cmp::Ordering;

use crate::registration::PersonRegistration;

/// Sortable columns displayed in the People tab table in left-to-right order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PeopleSortColumn {
    Name = 0,
    Member = 1,
    Cars = 2,
    Booths = 3,
    TShirts = 4,
    Owed = 5,
    Paid = 6,
    Due = 7,
}

impl PeopleSortColumn {
    /// All People table columns in display order.
    pub const ALL: [Self; 8] = [
        Self::Name,
        Self::Member,
        Self::Cars,
        Self::Booths,
        Self::TShirts,
        Self::Owed,
        Self::Paid,
        Self::Due,
    ];

    /// Converts a Slint column index (`0..=7`) to a `PeopleSortColumn`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Name),
            1 => Some(Self::Member),
            2 => Some(Self::Cars),
            3 => Some(Self::Booths),
            4 => Some(Self::TShirts),
            5 => Some(Self::Owed),
            6 => Some(Self::Paid),
            7 => Some(Self::Due),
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
            Self::Cars => "Cars",
            Self::Booths => "Booths",
            Self::TShirts => "Shirts",
            Self::Owed => "Owed",
            Self::Paid => "Paid",
            Self::Due => "Due",
        }
    }

    /// Returns the descriptive hover tooltip for this column header.
    pub const fn tooltip(self) -> &'static str {
        match self {
            Self::Name => "Sort by person name (Last, First).",
            Self::Member => "Sort by club membership status.",
            Self::Cars => "Sort by total registered vehicles.",
            Self::Booths => "Sort by total vendor booth spaces.",
            Self::TShirts => "Sort by total shirts ordered.",
            Self::Owed => "Sort by total fees owed.",
            Self::Paid => "Sort by total fees paid.",
            Self::Due => "Sort by remaining balance due.",
        }
    }
}

/// Sort direction for the active People table column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortDirection {
    #[default]
    Ascending,
    Descending,
}

impl SortDirection {
    /// Toggles between ascending and descending.
    pub const fn toggle(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }

    /// Returns `true` when the direction is ascending.
    pub const fn is_ascending(self) -> bool {
        matches!(self, Self::Ascending)
    }

    /// Returns the visual arrow indicator for this sort direction.
    pub const fn arrow(self) -> &'static str {
        match self {
            Self::Ascending => "▲",
            Self::Descending => "▼",
        }
    }
}

/// Formats an integer cent amount as USD, showing whole dollars when cents are zero
/// (e.g., `$25`) and two decimal places when cents are non-zero (e.g., `$12.34`).
///
/// Negative values are formatted with a leading minus sign (e.g., `-$10`, `-$10.50`).
/// Uses `i128` magnitude conversion so `i64::MIN` never overflows.
pub fn format_usd(cents: i64) -> String {
    let abs = i128::from(cents).unsigned_abs();
    let dollars = abs / 100;
    let remainder = abs % 100;
    if cents < 0 {
        if remainder == 0 {
            format!("-${dollars}")
        } else {
            format!("-${dollars}.{remainder:02}")
        }
    } else if remainder == 0 {
        format!("${dollars}")
    } else {
        format!("${dollars}.{remainder:02}")
    }
}

/// Formats a balance due in cents as USD, showing whole dollars when cents are zero
/// and two decimal places when cents are non-zero.
///
/// Non-negative balances render as `$25` or `$25.50`; negative (overpaid) balances render
/// in parentheses as `($10)` or `($10.50)`. Uses `i128` magnitude conversion so extreme
/// balances never overflow.
pub fn format_due_usd(due_cents: i128) -> String {
    let abs = due_cents.unsigned_abs();
    let dollars = abs / 100;
    let remainder = abs % 100;
    if due_cents < 0 {
        if remainder == 0 {
            format!("(${dollars})")
        } else {
            format!("(${dollars}.{remainder:02})")
        }
    } else if remainder == 0 {
        format!("${dollars}")
    } else {
        format!("${dollars}.{remainder:02}")
    }
}

/// Computed display and sort data for a single row in the People table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonRowData {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub display_name: String,
    pub is_club_member: bool,
    pub car_count: i64,
    pub booth_count: i128,
    pub tshirt_count: i128,
    pub owed_cents: i64,
    pub paid_cents: i64,
    pub due_cents: i128,
    pub owed_text: String,
    pub paid_text: String,
    pub due_text: String,
    pub is_overpaid: bool,
}

impl PersonRowData {
    /// Builds a `PersonRowData` snapshot from a full `PersonRegistration`.
    ///
    /// Sums vendor booth and t-shirt quantities and computes `due_cents` in `i128`
    /// so valid registrations accepted by `registration-core` never fail to display.
    pub fn from_registration(reg: &PersonRegistration) -> Self {
        let car_count = i64::try_from(reg.vehicles.len()).unwrap_or(i64::MAX);
        let booth_count: i128 = reg
            .vendor_booths
            .iter()
            .map(|booth| i128::from(booth.quantity))
            .sum();
        let tshirt_count: i128 = reg
            .tshirt_orders
            .iter()
            .map(|order| i128::from(order.quantity))
            .sum();

        let owed_cents = reg.fees_due_cents;
        let paid_cents = reg.person.fees_paid_cents;
        let due_cents = i128::from(owed_cents) - i128::from(paid_cents);

        Self {
            id: reg.person.id,
            first_name: reg.person.first_name.clone(),
            last_name: reg.person.last_name.clone(),
            display_name: format!("{}, {}", reg.person.last_name, reg.person.first_name),
            is_club_member: reg.person.is_club_member,
            car_count,
            booth_count,
            tshirt_count,
            owed_cents,
            paid_cents,
            due_cents,
            owed_text: format_usd(owed_cents),
            paid_text: format_usd(paid_cents),
            due_text: format_due_usd(due_cents),
            is_overpaid: due_cents < 0,
        }
    }
}

/// Compares two text strings case-insensitively using Unicode lowercase folding.
///
/// Strings that differ only in letter case compare as `Ordering::Equal` so the
/// caller's next field or tie-breaker determines the order.
pub fn cmp_text_ci(a: &str, b: &str) -> Ordering {
    a.to_lowercase().cmp(&b.to_lowercase())
}

fn compare_rows(
    column: PeopleSortColumn,
    direction: SortDirection,
    a: &PersonRowData,
    b: &PersonRowData,
) -> Ordering {
    let primary = match column {
        PeopleSortColumn::Name => cmp_text_ci(&a.last_name, &b.last_name)
            .then_with(|| cmp_text_ci(&a.first_name, &b.first_name)),
        // Club members appear first on ascending sort.
        PeopleSortColumn::Member => b.is_club_member.cmp(&a.is_club_member),
        PeopleSortColumn::Cars => a.car_count.cmp(&b.car_count),
        PeopleSortColumn::Booths => a.booth_count.cmp(&b.booth_count),
        PeopleSortColumn::TShirts => a.tshirt_count.cmp(&b.tshirt_count),
        PeopleSortColumn::Owed => a.owed_cents.cmp(&b.owed_cents),
        PeopleSortColumn::Paid => a.paid_cents.cmp(&b.paid_cents),
        PeopleSortColumn::Due => a.due_cents.cmp(&b.due_cents),
    };

    let directed = match direction {
        SortDirection::Ascending => primary,
        SortDirection::Descending => primary.reverse(),
    };

    directed
        .then_with(|| cmp_text_ci(&a.last_name, &b.last_name))
        .then_with(|| cmp_text_ci(&a.first_name, &b.first_name))
        .then_with(|| a.id.cmp(&b.id))
}

/// Summary totals computed over all displayed People rows.
///
/// `Owed` and `Paid` are intentionally omitted because no printed report totals them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeopleTableTotals {
    pub person_count: usize,
    pub member_count: usize,
    pub total_cars: i128,
    pub total_booths: i128,
    pub total_shirts: i128,
    pub total_due_cents: i128,
    pub name_text: String,
    pub member_text: String,
    pub cars_text: String,
    pub booths_text: String,
    pub shirts_text: String,
    pub due_text: String,
    pub is_overpaid: bool,
}

/// Holds the current rows and in-memory sort state for the People tab table.
#[derive(Debug, Clone)]
pub struct PeopleTableState {
    rows: Vec<PersonRowData>,
    sort_column: PeopleSortColumn,
    sort_direction: SortDirection,
}

impl Default for PeopleTableState {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            sort_column: PeopleSortColumn::Name,
            sort_direction: SortDirection::Ascending,
        }
    }
}

impl PeopleTableState {
    /// Clears rows and resets sorting to `Name` ascending.
    pub fn reset(&mut self) {
        self.rows.clear();
        self.sort_column = PeopleSortColumn::Name;
        self.sort_direction = SortDirection::Ascending;
    }

    /// Replaces table rows and sorts them with the current column and direction.
    pub fn set_rows(&mut self, rows: Vec<PersonRowData>) {
        self.rows = rows;
        self.sort_rows();
    }

    /// Updates sort state when a column header is clicked and re-sorts the rows.
    ///
    /// Clicking the active column toggles ascending/descending. Clicking a different
    /// column selects it in ascending order.
    pub fn click_header(&mut self, column: PeopleSortColumn) {
        if self.sort_column == column {
            self.sort_direction = self.sort_direction.toggle();
        } else {
            self.sort_column = column;
            self.sort_direction = SortDirection::Ascending;
        }
        self.sort_rows();
    }

    /// Returns the currently sorted column.
    pub const fn sort_column(&self) -> PeopleSortColumn {
        self.sort_column
    }

    /// Returns the current sort direction.
    pub const fn sort_direction(&self) -> SortDirection {
        self.sort_direction
    }

    /// Returns the sorted rows.
    pub fn rows(&self) -> &[PersonRowData] {
        &self.rows
    }

    /// Returns column totals over all displayed rows, or `None` when the table is empty.
    pub fn totals(&self) -> Option<PeopleTableTotals> {
        if self.rows.is_empty() {
            return None;
        }
        let person_count = self.rows.len();
        let member_count = self.rows.iter().filter(|r| r.is_club_member).count();
        let total_cars: i128 = self.rows.iter().map(|r| i128::from(r.car_count)).sum();
        let total_booths: i128 = self.rows.iter().map(|r| r.booth_count).sum();
        let total_shirts: i128 = self.rows.iter().map(|r| r.tshirt_count).sum();
        let total_due_cents: i128 = self.rows.iter().map(|r| r.due_cents).sum();
        Some(PeopleTableTotals {
            person_count,
            member_count,
            total_cars,
            total_booths,
            total_shirts,
            total_due_cents,
            name_text: format!("Total ({person_count})"),
            member_text: member_count.to_string(),
            cars_text: total_cars.to_string(),
            booths_text: total_booths.to_string(),
            shirts_text: total_shirts.to_string(),
            due_text: format_due_usd(total_due_cents),
            is_overpaid: total_due_cents < 0,
        })
    }

    fn sort_rows(&mut self) {
        let column = self.sort_column;
        let direction = self.sort_direction;
        self.rows
            .sort_by(|a, b| compare_rows(column, direction, a, b));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registration::{Person, TShirtOrder, TShirtSize, Vehicle, VendorBooth};

    fn row(
        id: i64,
        name: (&str, &str),
        is_club_member: bool,
        counts: (i64, i128, i128),
        money: (i64, i64),
    ) -> PersonRowData {
        let (first, last) = name;
        let (cars, booths, shirts) = counts;
        let (owed, paid) = money;
        let due = i128::from(owed) - i128::from(paid);
        PersonRowData {
            id,
            first_name: first.to_string(),
            last_name: last.to_string(),
            display_name: format!("{last}, {first}"),
            is_club_member,
            car_count: cars,
            booth_count: booths,
            tshirt_count: shirts,
            owed_cents: owed,
            paid_cents: paid,
            due_cents: due,
            owed_text: format_usd(owed),
            paid_text: format_usd(paid),
            due_text: format_due_usd(due),
            is_overpaid: due < 0,
        }
    }

    fn ids(state: &PeopleTableState) -> Vec<i64> {
        state.rows().iter().map(|r| r.id).collect()
    }

    #[test]
    fn formats_usd_and_due_including_extremes() {
        assert_eq!(format_usd(0), "$0");
        assert_eq!(format_usd(5), "$0.05");
        assert_eq!(format_usd(2500), "$25");
        assert_eq!(format_usd(1234), "$12.34");
        assert_eq!(format_usd(-1000), "-$10");
        assert_eq!(format_usd(-1050), "-$10.50");
        assert_eq!(format_usd(i64::MAX), "$92233720368547758.07");
        assert_eq!(format_usd(i64::MIN), "-$92233720368547758.08");

        assert_eq!(format_due_usd(0), "$0");
        assert_eq!(format_due_usd(1200), "$12");
        assert_eq!(format_due_usd(1234), "$12.34");
        assert_eq!(format_due_usd(-1000), "($10)");
        assert_eq!(format_due_usd(-1050), "($10.50)");
        assert_eq!(
            format_due_usd(i128::from(i64::MIN)),
            "($92233720368547758.08)"
        );
    }

    #[test]
    fn converts_registration_summing_quantities_and_marking_overpayment() {
        let reg = PersonRegistration {
            person: Person {
                id: 42,
                first_name: "Grace".to_string(),
                last_name: "Hopper".to_string(),
                street_address: "1 Navy Way".to_string(),
                city: "Arlington".to_string(),
                state: "VA".to_string(),
                zip: "22202".to_string(),
                phone: Some("5551112222".to_string()),
                email: Some("grace@example.com".to_string()),
                is_club_member: true,
                fees_paid_cents: 10000,
            },
            vehicles: vec![Vehicle {
                id: 1,
                person_id: 42,
                car_number: 1,
                year: 1966,
                make: "Ford".to_string(),
                model: "GT40".to_string(),
                is_featured: true,
            }],
            vendor_booths: vec![
                VendorBooth {
                    id: 1,
                    person_id: 42,
                    quantity: 2,
                    company_name: None,
                    description: "A".to_string(),
                },
                VendorBooth {
                    id: 2,
                    person_id: 42,
                    quantity: 3,
                    company_name: Some("B Co".to_string()),
                    description: "B".to_string(),
                },
            ],
            tshirt_orders: vec![
                TShirtOrder {
                    person_id: 42,
                    size: TShirtSize::M,
                    quantity: 4,
                },
                TShirtOrder {
                    person_id: 42,
                    size: TShirtSize::XL,
                    quantity: 2,
                },
            ],
            fees_due_cents: 8500,
            refund_due_cents: 1500,
        };

        let r = PersonRowData::from_registration(&reg);
        assert_eq!(r.display_name, "Hopper, Grace");
        assert!(r.is_club_member);
        assert_eq!(r.car_count, 1);
        assert_eq!(r.booth_count, 5);
        assert_eq!(r.tshirt_count, 6);
        assert_eq!(r.owed_text, "$85");
        assert_eq!(r.paid_text, "$100");
        assert_eq!(r.due_text, "($15)");
        assert!(r.is_overpaid);
    }

    #[test]
    fn sorting_all_columns_case_insensitive_members_first_and_reset() {
        let sample = vec![
            row(1, ("Alice", "smith"), true, (1, 0, 0), (1500, 1500)),
            row(2, ("Bob", "Adams"), false, (2, 3, 3), (26200, 10000)),
            row(3, ("Carol", "Adams"), true, (1, 0, 1), (3500, 5000)),
            row(4, ("Bob", "Adams"), false, (1, 1, 0), (7500, 7500)),
            row(5, ("Zack", "Zebra"), false, (0, 0, 10), (20000, 20000)),
        ];

        let mut state = PeopleTableState::default();
        assert_eq!(state.sort_column(), PeopleSortColumn::Name);
        assert_eq!(state.sort_direction(), SortDirection::Ascending);
        state.set_rows(sample);

        // Case-insensitive Name asc ('smith' < 'Zebra'), tie-break by ID.
        assert_eq!(ids(&state), vec![2, 4, 3, 1, 5]);

        state.click_header(PeopleSortColumn::Name);
        assert_eq!(state.sort_direction(), SortDirection::Descending);
        assert_eq!(ids(&state), vec![5, 1, 3, 2, 4]);

        // Club members first on Member ascending.
        state.click_header(PeopleSortColumn::Member);
        assert_eq!(state.sort_direction(), SortDirection::Ascending);
        assert_eq!(ids(&state), vec![3, 1, 2, 4, 5]);
        state.click_header(PeopleSortColumn::Member);
        assert_eq!(state.sort_direction(), SortDirection::Descending);
        assert_eq!(ids(&state), vec![2, 4, 5, 3, 1]);

        // Numeric & currency sorting.
        state.click_header(PeopleSortColumn::Cars);
        assert_eq!(ids(&state), vec![5, 4, 3, 1, 2]);
        state.click_header(PeopleSortColumn::Booths);
        assert_eq!(ids(&state), vec![3, 1, 5, 4, 2]);
        state.click_header(PeopleSortColumn::TShirts);
        assert_eq!(ids(&state), vec![4, 1, 3, 2, 5]);
        state.click_header(PeopleSortColumn::Owed);
        assert_eq!(ids(&state), vec![1, 3, 4, 5, 2]);
        state.click_header(PeopleSortColumn::Paid);
        assert_eq!(ids(&state), vec![1, 3, 4, 2, 5]);
        state.click_header(PeopleSortColumn::Due);
        assert_eq!(ids(&state), vec![3, 4, 1, 5, 2]);
        state.click_header(PeopleSortColumn::Due);
        assert_eq!(ids(&state), vec![2, 4, 1, 5, 3]);

        // Reset clears rows and returns to Name ascending.
        state.reset();
        assert!(state.rows().is_empty());
        assert_eq!(state.sort_column(), PeopleSortColumn::Name);
        assert_eq!(state.sort_direction(), SortDirection::Ascending);
    }

    #[test]
    fn sorting_case_only_ties_and_unicode_case_folding() {
        let sample = vec![
            row(6, ("Zoe", "françois"), false, (0, 0, 1), (0, 0)),
            row(3, ("bob", "Adams"), false, (0, 0, 1), (0, 0)),
            row(5, ("zack", "élodie"), false, (0, 0, 1), (0, 0)),
            row(2, ("Bob", "Adams"), false, (0, 0, 1), (0, 0)),
            row(1, ("Alice", "adams"), false, (0, 0, 1), (0, 0)),
            row(4, ("Anna", "Élodie"), false, (0, 0, 1), (0, 0)),
            row(7, ("Carl", "äcker"), false, (0, 0, 1), (0, 0)),
            row(8, ("Ben", "Äcker"), false, (0, 0, 1), (0, 0)),
        ];

        let mut state = PeopleTableState::default();
        state.set_rows(sample);
        // "adams, Alice" < "Adams, Bob" == "Adams, bob" (ID 2 < 3)
        // < "françois, Zoe" < "Äcker, Ben" < "äcker, Carl" < "Élodie, Anna" < "élodie, zack"
        assert_eq!(ids(&state), vec![1, 2, 3, 6, 8, 7, 4, 5]);

        state.click_header(PeopleSortColumn::Name);
        assert_eq!(ids(&state), vec![5, 4, 7, 8, 6, 2, 3, 1]);
    }

    #[test]
    fn from_registration_sums_extreme_quantities_without_overflow() {
        let reg = PersonRegistration {
            person: Person {
                id: i64::MAX,
                first_name: "A".to_string(),
                last_name: "B".to_string(),
                street_address: "1 St".to_string(),
                city: "C".to_string(),
                state: "IL".to_string(),
                zip: "60000".to_string(),
                phone: Some("5550000000".to_string()),
                email: Some("a@b.c".to_string()),
                is_club_member: false,
                fees_paid_cents: i64::MAX,
            },
            vehicles: Vec::new(),
            vendor_booths: vec![
                VendorBooth {
                    id: 1,
                    person_id: i64::MAX,
                    quantity: i64::MAX,
                    company_name: None,
                    description: "A".to_string(),
                },
                VendorBooth {
                    id: 2,
                    person_id: i64::MAX,
                    quantity: 1,
                    company_name: None,
                    description: "B".to_string(),
                },
            ],
            tshirt_orders: vec![
                TShirtOrder {
                    person_id: i64::MAX,
                    size: TShirtSize::M,
                    quantity: i64::MAX,
                },
                TShirtOrder {
                    person_id: i64::MAX,
                    size: TShirtSize::L,
                    quantity: 5,
                },
            ],
            fees_due_cents: 0,
            refund_due_cents: i64::MAX,
        };
        let row = PersonRowData::from_registration(&reg);
        assert_eq!(row.id, i64::MAX);
        assert_eq!(row.booth_count, i128::from(i64::MAX) + 1);
        assert_eq!(row.tshirt_count, i128::from(i64::MAX) + 5);
        assert_eq!(row.due_cents, -i128::from(i64::MAX));
        assert!(row.is_overpaid);
        assert_eq!(row.due_text, "($92233720368547758.07)");
    }

    #[test]
    fn arrow_indicators_and_column_lookup() {
        assert_eq!(SortDirection::Ascending.arrow(), "▲");
        assert_eq!(SortDirection::Descending.arrow(), "▼");
        for (idx, col) in PeopleSortColumn::ALL.into_iter().enumerate() {
            assert_eq!(PeopleSortColumn::from_index(idx as i32), Some(col));
            assert!(!col.tooltip().trim().is_empty());
        }
        assert_eq!(PeopleSortColumn::from_index(-1), None);
        assert_eq!(PeopleSortColumn::from_index(8), None);
    }

    #[test]
    fn totals_empty_normal_and_overpaid() {
        let mut state = PeopleTableState::default();
        assert!(state.totals().is_none());

        state.set_rows(vec![
            row(1, ("Alice", "Adams"), true, (2, 1, 3), (5000, 7000)),
            row(2, ("Bob", "Brown"), false, (1, 4, 2), (10000, 9500)),
        ]);
        let totals = state.totals().expect("people totals");
        assert_eq!(totals.name_text, "Total (2)");
        assert_eq!(totals.member_text, "1");
        assert_eq!(totals.cars_text, "3");
        assert_eq!(totals.booths_text, "5");
        assert_eq!(totals.shirts_text, "5");
        assert_eq!(totals.due_text, "($15)");
        assert!(totals.is_overpaid);

        state.reset();
        assert!(state.totals().is_none());
    }
}
