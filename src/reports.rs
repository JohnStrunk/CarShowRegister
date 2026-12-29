//! Pure report building, text wrapping, pagination, and PDF vector generation
//! for the four fixed Car Show Register printable reports.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::date_util::CalendarDate;
use crate::people_table::{SortDirection, format_due_usd};
use crate::registration::{PersonRegistration, ShowConfig};
use crate::view_tables::{
    OwnerRowData, OwnersFilter, OwnersSortColumn, OwnersTableState, TShirtRowData, TShirtsFilter,
    TShirtsSortColumn, TShirtsTableState, VehicleRowData, VehiclesFilter, VehiclesSortColumn,
    VehiclesTableState, VendorRowData, VendorsFilter, VendorsSortColumn, VendorsTableState,
    format_shirt_quantity,
};

/// Standard US Letter width in PostScript points (`8.5"`).
pub const US_LETTER_WIDTH_PT: f32 = 612.0;
/// Standard US Letter height in PostScript points (`11.0"`).
pub const US_LETTER_HEIGHT_PT: f32 = 792.0;
/// Default page margin on all four sides in PostScript points (`0.5"`).
pub const DEFAULT_MARGIN_PT: f32 = 36.0;

/// Checkmark glyph used for club membership in reports.
pub const MEMBER_CHECKMARK: &str = "✓";

/// Font size for the report title on each page (pt).
pub const TITLE_FONT_SIZE_PT: f32 = 15.0;
/// Line height for the report title block (pt).
pub const TITLE_BLOCK_HEIGHT_PT: f32 = 24.0;
/// Font size for the active filter summary lines between title and table header (pt).
pub const FILTER_FONT_SIZE_PT: f32 = 8.5;
/// Line height for each wrapped filter summary line (pt).
pub const FILTER_LINE_HEIGHT_PT: f32 = 11.0;
/// Space below the filter summary block before the column header band (pt).
pub const FILTER_BLOCK_PADDING_BOTTOM_PT: f32 = 5.0;
/// Font size for table column headings (pt).
pub const HEADER_FONT_SIZE_PT: f32 = 8.5;
/// Line height for column heading lines (pt).
pub const HEADER_LINE_HEIGHT_PT: f32 = 11.0;
/// Top and bottom padding inside the header row (pt).
pub const HEADER_PADDING_Y_PT: f32 = 5.0;
/// Font size for data and totals rows (pt).
pub const BODY_FONT_SIZE_PT: f32 = 8.0;
/// Line height for wrapped body lines (pt).
pub const BODY_LINE_HEIGHT_PT: f32 = 10.5;
/// Top and bottom padding inside each body/totals row (pt).
pub const BODY_PADDING_Y_PT: f32 = 3.5;
/// Horizontal padding inside each table cell (pt).
pub const CELL_PADDING_X_PT: f32 = 4.0;
/// Font size for the three-part page footer (pt).
pub const FOOTER_FONT_SIZE_PT: f32 = 8.0;
/// Reserved height for the footer area at the bottom of the printable box (pt).
pub const FOOTER_AREA_HEIGHT_PT: f32 = 20.0;
/// Fill color for column header bands and totals rows (`#ebebeb`).
pub const HEADER_TOTALS_FILL_RGB: (u8, u8, u8) = (235, 235, 235);
/// Fill color for shaded alternating data rows (`#f2f2f2`).
pub const DATA_ROW_ALT_FILL_RGB: (u8, u8, u8) = (242, 242, 242);

/// Returns the background fill RGB color for a row on a report page.
///
/// Totals rows always use `HEADER_TOTALS_FILL_RGB`. Data rows reset shading on
/// every page: even `page_row_index` values are unshaded (`None`), and odd
/// `page_row_index` values use `DATA_ROW_ALT_FILL_RGB`.
pub const fn row_fill_rgb(page_row_index: usize, is_totals: bool) -> Option<(u8, u8, u8)> {
    if is_totals {
        Some(HEADER_TOTALS_FILL_RGB)
    } else if page_row_index % 2 == 1 {
        Some(DATA_ROW_ALT_FILL_RGB)
    } else {
        None
    }
}

/// Horizontal text alignment within a report column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

/// Column layout metadata for one column of a report table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColumnSpec {
    pub label: &'static str,
    pub width_pt: f32,
    pub align: TextAlign,
}

const OWNERS_COLUMNS: [ColumnSpec; 6] = [
    ColumnSpec {
        label: "Name",
        width_pt: 115.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Member",
        width_pt: 46.0,
        align: TextAlign::Center,
    },
    ColumnSpec {
        label: "Phone",
        width_pt: 82.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Email",
        width_pt: 147.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Vehicle Numbers",
        width_pt: 84.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Amt Due",
        width_pt: 66.0,
        align: TextAlign::Right,
    },
];

const VEHICLES_COLUMNS: [ColumnSpec; 8] = [
    ColumnSpec {
        label: "Car Number",
        width_pt: 52.0,
        align: TextAlign::Right,
    },
    ColumnSpec {
        label: "Year",
        width_pt: 34.0,
        align: TextAlign::Center,
    },
    ColumnSpec {
        label: "Make",
        width_pt: 74.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Model",
        width_pt: 84.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Name",
        width_pt: 116.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Featured",
        width_pt: 46.0,
        align: TextAlign::Center,
    },
    ColumnSpec {
        label: "Member",
        width_pt: 44.0,
        align: TextAlign::Center,
    },
    ColumnSpec {
        label: "Phone",
        width_pt: 90.0,
        align: TextAlign::Left,
    },
];

const VENDORS_COLUMNS: [ColumnSpec; 6] = [
    ColumnSpec {
        label: "Name",
        width_pt: 105.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Company",
        width_pt: 95.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Phone",
        width_pt: 80.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Spaces",
        width_pt: 44.0,
        align: TextAlign::Right,
    },
    ColumnSpec {
        label: "Description",
        width_pt: 150.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Amt Due",
        width_pt: 66.0,
        align: TextAlign::Right,
    },
];

const TSHIRTS_COLUMNS: [ColumnSpec; 9] = [
    ColumnSpec {
        label: "Name",
        width_pt: 148.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "Phone",
        width_pt: 84.0,
        align: TextAlign::Left,
    },
    ColumnSpec {
        label: "S",
        width_pt: 36.0,
        align: TextAlign::Right,
    },
    ColumnSpec {
        label: "M",
        width_pt: 36.0,
        align: TextAlign::Right,
    },
    ColumnSpec {
        label: "L",
        width_pt: 36.0,
        align: TextAlign::Right,
    },
    ColumnSpec {
        label: "XL",
        width_pt: 36.0,
        align: TextAlign::Right,
    },
    ColumnSpec {
        label: "XXL",
        width_pt: 40.0,
        align: TextAlign::Right,
    },
    ColumnSpec {
        label: "XXXL",
        width_pt: 44.0,
        align: TextAlign::Right,
    },
    ColumnSpec {
        label: "Amt Due",
        width_pt: 80.0,
        align: TextAlign::Right,
    },
];

/// Sort specification matching a view tab's active sort column and direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportSort {
    Owners(OwnersSortColumn, SortDirection),
    Vehicles(VehiclesSortColumn, SortDirection),
    Vendors(VendorsSortColumn, SortDirection),
    Shirts(TShirtsSortColumn, SortDirection),
}

impl ReportSort {
    /// Returns the `ReportKind` corresponding to this sort variant.
    pub const fn kind(self) -> ReportKind {
        match self {
            Self::Owners(_, _) => ReportKind::RegisteredOwners,
            Self::Vehicles(_, _) => ReportKind::RegisteredVehicles,
            Self::Vendors(_, _) => ReportKind::RegisteredVendors,
            Self::Shirts(_, _) => ReportKind::TShirtsOrdered,
        }
    }

    /// Returns the zero-based column index sorted by this specification.
    pub const fn sort_column_index(self) -> usize {
        match self {
            Self::Owners(col, _) => col.index() as usize,
            Self::Vehicles(col, _) => col.index() as usize,
            Self::Vendors(col, _) => col.index() as usize,
            Self::Shirts(col, _) => col.index() as usize,
        }
    }

    /// Returns the sort direction of this specification.
    pub const fn direction(self) -> SortDirection {
        match self {
            Self::Owners(_, dir)
            | Self::Vehicles(_, dir)
            | Self::Vendors(_, dir)
            | Self::Shirts(_, dir) => dir,
        }
    }
}

/// Active filter criteria matching a view tab's filter state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportFilter {
    Owners(OwnersFilter),
    Vehicles(VehiclesFilter),
    Vendors(VendorsFilter),
    Shirts(TShirtsFilter),
}

impl ReportFilter {
    /// Returns an unfiltered (clear) filter matching `kind`.
    pub fn default_for(kind: ReportKind) -> Self {
        match kind {
            ReportKind::RegisteredOwners => Self::Owners(OwnersFilter::default()),
            ReportKind::RegisteredVehicles => Self::Vehicles(VehiclesFilter::default()),
            ReportKind::RegisteredVendors => Self::Vendors(VendorsFilter::default()),
            ReportKind::TShirtsOrdered => Self::Shirts(TShirtsFilter::default()),
        }
    }

    /// Returns the formatted header summary string when any filter is active.
    pub fn summary_text(&self) -> Option<String> {
        match self {
            Self::Owners(f) => f.summary_text(),
            Self::Vehicles(f) => f.summary_text(),
            Self::Vendors(f) => f.summary_text(),
            Self::Shirts(f) => f.summary_text(),
        }
    }
}

/// Fixed set of printable reports exposed via the view tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReportKind {
    RegisteredOwners = 0,
    RegisteredVehicles = 1,
    RegisteredVendors = 2,
    TShirtsOrdered = 3,
}

impl ReportKind {
    /// All four report kinds in display order.
    pub const ALL: [Self; 4] = [
        Self::RegisteredOwners,
        Self::RegisteredVehicles,
        Self::RegisteredVendors,
        Self::TShirtsOrdered,
    ];

    /// Converts a zero-based Slint callback index (`0..=3`) to a `ReportKind`.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::RegisteredOwners),
            1 => Some(Self::RegisteredVehicles),
            2 => Some(Self::RegisteredVendors),
            3 => Some(Self::TShirtsOrdered),
            _ => None,
        }
    }

    /// Returns the zero-based callback index for this report.
    pub const fn index(self) -> i32 {
        self as i32
    }

    /// Returns the default sort order matching the tab's initial sort state.
    pub const fn default_sort(self) -> ReportSort {
        match self {
            Self::RegisteredOwners => {
                ReportSort::Owners(OwnersSortColumn::Name, SortDirection::Ascending)
            }
            Self::RegisteredVehicles => {
                ReportSort::Vehicles(VehiclesSortColumn::CarNumber, SortDirection::Ascending)
            }
            Self::RegisteredVendors => {
                ReportSort::Vendors(VendorsSortColumn::Name, SortDirection::Ascending)
            }
            Self::TShirtsOrdered => {
                ReportSort::Shirts(TShirtsSortColumn::Name, SortDirection::Ascending)
            }
        }
    }

    /// Returns the report title printed at the top of every page.
    pub const fn title(self) -> &'static str {
        match self {
            Self::RegisteredOwners => "Registered Owners",
            Self::RegisteredVehicles => "Registered Vehicles",
            Self::RegisteredVendors => "Registered Vendors",
            Self::TShirtsOrdered => "Shirts Ordered",
        }
    }

    /// Returns the informational message describing an empty report.
    pub const fn empty_message(self) -> &'static str {
        match self {
            Self::RegisteredOwners => "No owners registered.",
            Self::RegisteredVehicles => "No vehicles registered.",
            Self::RegisteredVendors => "No vendors registered.",
            Self::TShirtsOrdered => "No shirts ordered.",
        }
    }

    /// Returns the descriptive hover tooltip for this tab's Print button.
    pub const fn tooltip(self) -> &'static str {
        match self {
            Self::RegisteredOwners => "Print the Registered Owners report in the current order.",
            Self::RegisteredVehicles => {
                "Print the Registered Vehicles report in the current order."
            }
            Self::RegisteredVendors => "Print the Registered Vendors report in the current order.",
            Self::TShirtsOrdered => "Print the Shirts Ordered report in the current order.",
        }
    }

    /// Returns the ordered column definitions for this report.
    pub const fn columns(self) -> &'static [ColumnSpec] {
        match self {
            Self::RegisteredOwners => &OWNERS_COLUMNS,
            Self::RegisteredVehicles => &VEHICLES_COLUMNS,
            Self::RegisteredVendors => &VENDORS_COLUMNS,
            Self::TShirtsOrdered => &TSHIRTS_COLUMNS,
        }
    }

    /// Finds a `ReportKind` by its exact display title.
    pub fn from_title(title: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.title() == title)
    }
}

/// Physical page dimensions and uniform margin in PostScript points (`72 pt = 1 in`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSpec {
    pub width_pt: f32,
    pub height_pt: f32,
    pub margin_pt: f32,
}

impl PageSpec {
    /// US Letter (`8.5" x 11.0"`), Portrait orientation, `0.5"` margins on all sides.
    pub const US_LETTER_PORTRAIT: Self = Self {
        width_pt: US_LETTER_WIDTH_PT,
        height_pt: US_LETTER_HEIGHT_PT,
        margin_pt: DEFAULT_MARGIN_PT,
    };

    /// US Letter (`11.0" x 8.5"`), Landscape orientation, `0.5"` margins on all sides.
    pub const US_LETTER_LANDSCAPE: Self = Self {
        width_pt: US_LETTER_HEIGHT_PT,
        height_pt: US_LETTER_WIDTH_PT,
        margin_pt: DEFAULT_MARGIN_PT,
    };

    /// Printable width inside left and right margins.
    pub fn content_width_pt(self) -> f32 {
        (self.width_pt - 2.0 * self.margin_pt).max(1.0)
    }

    /// Printable height inside top and bottom margins.
    pub fn content_height_pt(self) -> f32 {
        (self.height_pt - 2.0 * self.margin_pt).max(1.0)
    }
}

impl Default for PageSpec {
    fn default() -> Self {
        Self::US_LETTER_PORTRAIT
    }
}

/// Local calendar date and time (hour `0..=23`, minute `0..=59`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalDateTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

impl LocalDateTime {
    /// Returns the current local date and time from the operating system clock.
    pub fn now_local() -> Self {
        platform_now_local()
    }

    /// Formats the date and time as `MM/DD/YYYY h:mm AM/PM`.
    pub fn format_report_timestamp(self) -> String {
        let (hour_12, meridiem) = match self.hour {
            0 => (12, "AM"),
            1..=11 => (self.hour, "AM"),
            12 => (12, "PM"),
            h => (h - 12, "PM"),
        };
        format!(
            "{:02}/{:02}/{:04} {}:{:02} {}",
            self.month, self.day, self.year, hour_12, self.minute, meridiem
        )
    }
}

#[cfg(target_os = "windows")]
fn platform_now_local() -> LocalDateTime {
    #[repr(C)]
    struct SystemTime {
        w_year: u16,
        w_month: u16,
        w_day_of_week: u16,
        w_day: u16,
        w_hour: u16,
        w_minute: u16,
        w_second: u16,
        w_milliseconds: u16,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
    }

    let mut st = SystemTime {
        w_year: 0,
        w_month: 0,
        w_day_of_week: 0,
        w_day: 0,
        w_hour: 0,
        w_minute: 0,
        w_second: 0,
        w_milliseconds: 0,
    };
    // SAFETY: `st` is a properly aligned, mutable `SYSTEMTIME` struct passed by valid pointer.
    unsafe {
        GetLocalTime(&mut st);
    }
    LocalDateTime {
        year: i32::from(st.w_year),
        month: st.w_month.clamp(1, 12) as u8,
        day: st.w_day.clamp(1, 31) as u8,
        hour: st.w_hour.min(23) as u8,
        minute: st.w_minute.min(59) as u8,
    }
}

#[cfg(unix)]
fn platform_now_local() -> LocalDateTime {
    use std::mem::MaybeUninit;
    use std::time::{SystemTime, UNIX_EPOCH};

    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as libc::time_t)
        .unwrap_or(0);
    let mut tm = MaybeUninit::<libc::tm>::zeroed();
    // SAFETY: `secs` and `tm` are valid pointers; `localtime_r` initializes `tm` on success.
    let ptr = unsafe { libc::localtime_r(&secs, tm.as_mut_ptr()) };
    if ptr.is_null() {
        return LocalDateTime {
            year: 1970,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
        };
    }
    // SAFETY: `localtime_r` returned a non-null pointer indicating `tm` is initialized.
    let tm = unsafe { tm.assume_init() };
    LocalDateTime {
        year: tm.tm_year + 1900,
        month: (tm.tm_mon + 1).clamp(1, 12) as u8,
        day: tm.tm_mday.clamp(1, 31) as u8,
        hour: tm.tm_hour.clamp(0, 23) as u8,
        minute: tm.tm_min.clamp(0, 59) as u8,
    }
}

#[cfg(not(any(target_os = "windows", unix)))]
fn platform_now_local() -> LocalDateTime {
    let today = crate::date_util::today_utc();
    LocalDateTime {
        year: today.year,
        month: today.month,
        day: today.day,
        hour: 0,
        minute: 0,
    }
}

fn format_iso_date_us(iso: &str) -> String {
    CalendarDate::parse_iso(iso)
        .map(CalendarDate::format_us)
        .unwrap_or_else(|| iso.trim().to_string())
}

/// Formats the left footer string from the show's configured name and dates.
pub fn format_show_footer(config: &ShowConfig) -> String {
    let name = config
        .info
        .show_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let date_range = match (
        config
            .info
            .start_date
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
        config
            .info
            .end_date
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    ) {
        (Some(start), Some(end)) => {
            let start_us = format_iso_date_us(start);
            let end_us = format_iso_date_us(end);
            if start_us == end_us {
                Some(start_us)
            } else {
                Some(format!("{start_us} - {end_us}"))
            }
        }
        (Some(start), None) => Some(format_iso_date_us(start)),
        (None, Some(end)) => Some(format_iso_date_us(end)),
        (None, None) => None,
    };

    match (name, date_range) {
        (Some(n), Some(d)) => format!("{n} ({d})"),
        (Some(n), None) => n.to_string(),
        (None, Some(d)) => d,
        (None, None) => String::new(),
    }
}

/// Unpaginated table data for a single generated report.
#[derive(Debug, Clone, PartialEq)]
pub struct ReportTable {
    pub kind: ReportKind,
    pub title: String,
    pub sort: ReportSort,
    pub filter_summary: Option<String>,
    pub columns: Vec<ColumnSpec>,
    pub rows: Vec<Vec<String>>,
    pub totals_row: Vec<String>,
    pub footer_left: String,
    pub footer_right: String,
}

/// One row after text wrapping to column widths.
#[derive(Debug, Clone, PartialEq)]
pub struct WrappedRow {
    pub cells: Vec<Vec<String>>,
    pub height_pt: f32,
    pub is_totals: bool,
}

/// One paginated page ready for printing or PDF rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct ReportPage {
    pub page_number: usize,
    pub total_pages: usize,
    pub title: String,
    pub sort_column_index: usize,
    pub sort_direction: SortDirection,
    pub filter_lines: Vec<String>,
    pub filter_block_height_pt: f32,
    pub columns: Vec<ColumnSpec>,
    pub wrapped_headers: Vec<Vec<String>>,
    pub header_height_pt: f32,
    pub rows: Vec<WrappedRow>,
    pub footer_left: String,
    pub footer_center: String,
    pub footer_right: String,
}

/// Complete paginated report document passed to native print backends.
#[derive(Debug, Clone, PartialEq)]
pub struct PaginatedReport {
    pub kind: ReportKind,
    pub title: String,
    pub page_spec: PageSpec,
    pub pages: Vec<ReportPage>,
}

fn format_vehicle_count(count: usize) -> String {
    if count == 1 {
        "1 vehicle".to_string()
    } else {
        format!("{count} vehicles")
    }
}

fn format_bool_mark(flag: bool) -> String {
    if flag {
        MEMBER_CHECKMARK.to_string()
    } else {
        String::new()
    }
}

/// Builds an unpaginated `ReportTable` for `kind` using its default tab sort order.
///
/// Returns `None` when no records match the report.
pub fn build_report_table(
    kind: ReportKind,
    config: &ShowConfig,
    registrations: &[PersonRegistration],
    generated_at: LocalDateTime,
) -> Option<ReportTable> {
    build_report_table_sorted(config, registrations, generated_at, kind.default_sort())
}

/// Builds an unpaginated `ReportTable` using the requested view-tab sort order.
///
/// Returns `None` when no records match the report.
pub fn build_report_table_sorted(
    config: &ShowConfig,
    registrations: &[PersonRegistration],
    generated_at: LocalDateTime,
    sort: ReportSort,
) -> Option<ReportTable> {
    let filter = ReportFilter::default_for(sort.kind());
    build_report_table_sorted_filtered(config, registrations, generated_at, sort, &filter)
}

/// Builds an unpaginated `ReportTable` using the requested sort order and active filters.
///
/// Totals summarize only rows passing the active filters. Returns `None` when no records match.
pub fn build_report_table_sorted_filtered(
    config: &ShowConfig,
    registrations: &[PersonRegistration],
    generated_at: LocalDateTime,
    sort: ReportSort,
    filter: &ReportFilter,
) -> Option<ReportTable> {
    let kind = sort.kind();
    let (rows, totals_row, filter_summary) = match (sort, filter) {
        (ReportSort::Owners(col, dir), ReportFilter::Owners(f)) => {
            build_owners_rows(registrations, col, dir, f)?
        }
        (ReportSort::Vehicles(col, dir), ReportFilter::Vehicles(f)) => {
            build_vehicles_rows(registrations, col, dir, f)?
        }
        (ReportSort::Vendors(col, dir), ReportFilter::Vendors(f)) => {
            build_vendors_rows(registrations, col, dir, f)?
        }
        (ReportSort::Shirts(col, dir), ReportFilter::Shirts(f)) => {
            build_tshirts_rows(registrations, col, dir, f)?
        }
        _ => return None,
    };

    Some(ReportTable {
        kind,
        title: kind.title().to_string(),
        sort,
        filter_summary,
        columns: kind.columns().to_vec(),
        rows,
        totals_row,
        footer_left: format_show_footer(config),
        footer_right: generated_at.format_report_timestamp(),
    })
}

type BuiltRows = (Vec<Vec<String>>, Vec<String>, Option<String>);

fn build_owners_rows(
    registrations: &[PersonRegistration],
    sort_column: OwnersSortColumn,
    sort_direction: SortDirection,
    filter: &OwnersFilter,
) -> Option<BuiltRows> {
    let mut state = OwnersTableState::default();
    state.set_sort(sort_column, sort_direction);
    state.set_filter(filter.clone());
    state.set_rows(OwnerRowData::from_registrations(registrations));
    if state.rows().is_empty() {
        return None;
    }

    let owner_count = state.rows().len();
    let member_count = state.rows().iter().filter(|r| r.is_club_member).count();
    let vehicle_count: usize = state.rows().iter().map(|r| r.car_numbers.len()).sum();
    let total_due_cents: i128 = state.rows().iter().map(|r| r.due_cents).sum();

    let rows = state
        .rows()
        .iter()
        .map(|r| {
            vec![
                r.display_name.clone(),
                format_bool_mark(r.is_club_member),
                r.phone_text.clone(),
                r.email_text.clone(),
                r.vehicle_numbers_text.clone(),
                r.due_text.clone(),
            ]
        })
        .collect();
    let totals = vec![
        format!("Total ({owner_count})"),
        member_count.to_string(),
        String::new(),
        String::new(),
        format_vehicle_count(vehicle_count),
        format_due_usd(total_due_cents),
    ];
    Some((rows, totals, state.filter().summary_text()))
}

fn build_vehicles_rows(
    registrations: &[PersonRegistration],
    sort_column: VehiclesSortColumn,
    sort_direction: SortDirection,
    filter: &VehiclesFilter,
) -> Option<BuiltRows> {
    let mut state = VehiclesTableState::default();
    state.set_sort(sort_column, sort_direction);
    state.set_filter(filter.clone());
    state.set_rows(VehicleRowData::from_registrations(registrations));
    if state.rows().is_empty() {
        return None;
    }

    let total_vehicles = state.rows().len();
    let featured_vehicles = state.rows().iter().filter(|r| r.is_featured).count();
    let member_vehicles = state.rows().iter().filter(|r| r.is_club_member).count();
    let rows = state
        .rows()
        .iter()
        .map(|r| {
            vec![
                r.car_number.to_string(),
                r.year.to_string(),
                r.make.clone(),
                r.model.clone(),
                r.display_name.clone(),
                format_bool_mark(r.is_featured),
                format_bool_mark(r.is_club_member),
                r.phone_text.clone(),
            ]
        })
        .collect();
    let totals = vec![
        "Total".to_string(),
        String::new(),
        format_vehicle_count(total_vehicles),
        String::new(),
        String::new(),
        featured_vehicles.to_string(),
        member_vehicles.to_string(),
        String::new(),
    ];
    Some((rows, totals, state.filter().summary_text()))
}

fn build_vendors_rows(
    registrations: &[PersonRegistration],
    sort_column: VendorsSortColumn,
    sort_direction: SortDirection,
    filter: &VendorsFilter,
) -> Option<BuiltRows> {
    let mut state = VendorsTableState::default();
    state.set_sort(sort_column, sort_direction);
    state.set_filter(filter.clone());
    state.set_rows(VendorRowData::from_registrations(registrations));
    if state.rows().is_empty() {
        return None;
    }

    let booth_count = state.rows().len();
    let total_spaces: i128 = state.rows().iter().map(|r| i128::from(r.quantity)).sum();
    let mut seen_people = BTreeSet::new();
    let total_due_cents: i128 = state
        .rows()
        .iter()
        .filter(|r| seen_people.insert(r.person_id))
        .map(|r| r.due_cents)
        .sum();
    let rows = state
        .rows()
        .iter()
        .map(|r| {
            vec![
                r.display_name.clone(),
                r.company_text.clone(),
                r.phone_text.clone(),
                r.quantity.to_string(),
                r.description.clone(),
                r.due_text.clone(),
            ]
        })
        .collect();
    let totals = vec![
        format!("Total ({booth_count})"),
        String::new(),
        String::new(),
        total_spaces.to_string(),
        String::new(),
        format_due_usd(total_due_cents),
    ];
    Some((rows, totals, state.filter().summary_text()))
}

fn build_tshirts_rows(
    registrations: &[PersonRegistration],
    sort_column: TShirtsSortColumn,
    sort_direction: SortDirection,
    filter: &TShirtsFilter,
) -> Option<BuiltRows> {
    let mut state = TShirtsTableState::default();
    state.set_sort(sort_column, sort_direction);
    state.set_filter(filter.clone());
    state.set_rows(TShirtRowData::from_registrations(registrations));
    if state.rows().is_empty() {
        return None;
    }

    let person_count = state.rows().len();
    let mut size_totals = [0_i128; 6];
    let mut total_due_cents: i128 = 0;
    for r in state.rows() {
        for (i, qty) in r.quantities.iter().enumerate() {
            size_totals[i] += i128::from(*qty);
        }
        total_due_cents += r.due_cents;
    }

    let rows = state
        .rows()
        .iter()
        .map(|r| {
            let mut cells = Vec::with_capacity(9);
            cells.push(r.display_name.clone());
            cells.push(r.phone_text.clone());
            for qty in r.quantities {
                cells.push(format_shirt_quantity(qty));
            }
            cells.push(r.due_text.clone());
            cells
        })
        .collect();
    let mut totals = Vec::with_capacity(9);
    totals.push(format!("Total ({person_count})"));
    totals.push(String::new());
    for sum in size_totals {
        if sum == 0 {
            totals.push("-".to_string());
        } else {
            totals.push(sum.to_string());
        }
    }
    totals.push(format_due_usd(total_due_cents));
    Some((rows, totals, state.filter().summary_text()))
}

/// Estimates the rendered width of one Unicode character in a Helvetica-like sans-serif font.
pub fn estimate_char_width_pt(ch: char, font_size_pt: f32) -> f32 {
    let factor = match ch {
        'i' | 'l' | 'I' | '|' | '!' | '.' | ',' | ':' | ';' | '\'' | '`' => 0.28,
        ' ' | '-' | '(' | ')' | '[' | ']' | '{' | '}' | '/' | '\\' | 't' | 'f' | 'j' | 'r' => 0.36,
        'm' | 'w' | 'M' | 'W' | '@' | '%' | '✓' => 0.86,
        '▲' | '▼' => 0.72,
        'A'..='Z' => 0.68,
        '0'..='9' | '$' | '+' | '=' | '#' | '&' => 0.58,
        _ => 0.54,
    };
    factor * font_size_pt
}

/// Estimates the rendered width of `text` in points for a Helvetica-like font.
pub fn estimate_text_width_pt(text: &str, font_size_pt: f32) -> f32 {
    text.chars()
        .map(|ch| estimate_char_width_pt(ch, font_size_pt))
        .sum()
}

/// Wraps `text` to fit within `max_width_pt` at `font_size_pt`.
///
/// Breaks at whitespace when possible and splits long unbroken tokens at character boundaries
/// so no characters are dropped or clipped. Always returns at least one line.
pub fn wrap_text(text: &str, max_width_pt: f32, font_size_pt: f32) -> Vec<String> {
    let usable_width = max_width_pt.max(estimate_char_width_pt('W', font_size_pt));
    let mut lines = Vec::new();

    for paragraph in text.split('\n') {
        let mut current = String::new();
        let mut current_width = 0.0_f32;
        let space_width = estimate_char_width_pt(' ', font_size_pt);

        for word in paragraph.split_whitespace() {
            let word_width = estimate_text_width_pt(word, font_size_pt);
            if current.is_empty() {
                if word_width <= usable_width {
                    current.push_str(word);
                    current_width = word_width;
                } else {
                    push_broken_token(word, usable_width, font_size_pt, &mut lines, &mut current);
                    current_width = estimate_text_width_pt(&current, font_size_pt);
                }
            } else if current_width + space_width + word_width <= usable_width {
                current.push(' ');
                current.push_str(word);
                current_width += space_width + word_width;
            } else {
                lines.push(std::mem::take(&mut current));
                if word_width <= usable_width {
                    current.push_str(word);
                    current_width = word_width;
                } else {
                    push_broken_token(word, usable_width, font_size_pt, &mut lines, &mut current);
                    current_width = estimate_text_width_pt(&current, font_size_pt);
                }
            }
        }

        if !current.is_empty() {
            lines.push(current);
        } else if paragraph.trim().is_empty() && text.contains('\n') {
            lines.push(String::new());
        }
    }

    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn push_broken_token(
    token: &str,
    usable_width: f32,
    font_size_pt: f32,
    lines: &mut Vec<String>,
    current: &mut String,
) {
    let mut width = 0.0_f32;
    for ch in token.chars() {
        let ch_width = estimate_char_width_pt(ch, font_size_pt);
        if !current.is_empty() && width + ch_width > usable_width {
            lines.push(std::mem::take(current));
            width = 0.0;
        }
        current.push(ch);
        width += ch_width;
    }
}

fn wrap_row(
    cells: &[String],
    columns: &[ColumnSpec],
    font_size_pt: f32,
    line_height_pt: f32,
    padding_y_pt: f32,
    is_totals: bool,
) -> WrappedRow {
    let wrapped_cells: Vec<Vec<String>> = columns
        .iter()
        .enumerate()
        .map(|(idx, col)| {
            let text = cells.get(idx).map(String::as_str).unwrap_or("");
            let inner_width = (col.width_pt - 2.0 * CELL_PADDING_X_PT).max(1.0);
            wrap_text(text, inner_width, font_size_pt)
        })
        .collect();
    let max_lines = wrapped_cells.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let height_pt = (max_lines as f32) * line_height_pt + 2.0 * padding_y_pt;
    WrappedRow {
        cells: wrapped_cells,
        height_pt,
        is_totals,
    }
}

/// Paginates `table` onto pages sized by `page_spec`, repeating the title, column headings,
/// and three-part footer on every page without splitting any row across pages.
pub fn paginate_report(table: &ReportTable, page_spec: PageSpec) -> PaginatedReport {
    let sort_column_index = table.sort.sort_column_index();
    let sort_direction = table.sort.direction();
    let wrapped_headers: Vec<Vec<String>> = table
        .columns
        .iter()
        .enumerate()
        .map(|(idx, col)| {
            let inner_width = (col.width_pt - 2.0 * CELL_PADDING_X_PT).max(1.0);
            if idx == sort_column_index {
                let heading = format!("{} {}", col.label, sort_direction.arrow());
                wrap_text(&heading, inner_width, HEADER_FONT_SIZE_PT)
            } else {
                wrap_text(col.label, inner_width, HEADER_FONT_SIZE_PT)
            }
        })
        .collect();
    let header_lines = wrapped_headers
        .iter()
        .map(Vec::len)
        .max()
        .unwrap_or(1)
        .max(1);
    let header_height_pt =
        (header_lines as f32) * HEADER_LINE_HEIGHT_PT + 2.0 * HEADER_PADDING_Y_PT;

    let table_width_pt: f32 = table.columns.iter().map(|c| c.width_pt).sum();
    let filter_lines: Vec<String> = table
        .filter_summary
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|text| wrap_text(text, table_width_pt, FILTER_FONT_SIZE_PT))
        .unwrap_or_default();
    let filter_block_height_pt = if filter_lines.is_empty() {
        0.0
    } else {
        (filter_lines.len() as f32) * FILTER_LINE_HEIGHT_PT + FILTER_BLOCK_PADDING_BOTTOM_PT
    };

    let available_body_height_pt = (page_spec.content_height_pt()
        - TITLE_BLOCK_HEIGHT_PT
        - filter_block_height_pt
        - header_height_pt
        - FOOTER_AREA_HEIGHT_PT)
        .max(BODY_LINE_HEIGHT_PT + 2.0 * BODY_PADDING_Y_PT);

    let mut all_rows: Vec<WrappedRow> = table
        .rows
        .iter()
        .map(|r| {
            wrap_row(
                r,
                &table.columns,
                BODY_FONT_SIZE_PT,
                BODY_LINE_HEIGHT_PT,
                BODY_PADDING_Y_PT,
                false,
            )
        })
        .collect();

    if !table.totals_row.is_empty() {
        all_rows.push(wrap_row(
            &table.totals_row,
            &table.columns,
            BODY_FONT_SIZE_PT,
            BODY_LINE_HEIGHT_PT,
            BODY_PADDING_Y_PT,
            true,
        ));
    }

    let mut page_buckets: Vec<Vec<WrappedRow>> = Vec::new();
    let mut current_bucket: Vec<WrappedRow> = Vec::new();
    let mut used_height_pt = 0.0_f32;

    for row in all_rows {
        let row_h = row.height_pt;
        if !current_bucket.is_empty() && used_height_pt + row_h > available_body_height_pt {
            page_buckets.push(std::mem::take(&mut current_bucket));
            used_height_pt = 0.0;
        }
        used_height_pt += row_h;
        current_bucket.push(row);
    }

    if !current_bucket.is_empty() || page_buckets.is_empty() {
        page_buckets.push(current_bucket);
    }

    let total_pages = page_buckets.len();
    let pages = page_buckets
        .into_iter()
        .enumerate()
        .map(|(idx, rows)| {
            let page_number = idx + 1;
            ReportPage {
                page_number,
                total_pages,
                title: table.title.clone(),
                sort_column_index,
                sort_direction,
                filter_lines: filter_lines.clone(),
                filter_block_height_pt,
                columns: table.columns.clone(),
                wrapped_headers: wrapped_headers.clone(),
                header_height_pt,
                rows,
                footer_left: table.footer_left.clone(),
                footer_center: format!("{page_number}/{total_pages}"),
                footer_right: table.footer_right.clone(),
            }
        })
        .collect();

    PaginatedReport {
        kind: table.kind,
        title: table.title.clone(),
        page_spec,
        pages,
    }
}

// ============================================================================
// Pure-Rust PDF 1.4 vector generator (used for Linux/macOS native printing)
// ============================================================================

pub(crate) fn pdf_escape_winansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            ' '..='~' => out.push(ch),
            '\u{00A0}'..='\u{00FF}' => {
                let _ = write!(out, "\\{:03o}", ch as u32);
            }
            '–' => out.push_str("\\226"),
            '—' => out.push_str("\\227"),
            '’' | '‘' => out.push('\''),
            '“' | '”' => out.push('"'),
            '…' => out.push_str("..."),
            _ => out.push('?'),
        }
    }
    out
}

fn aligned_x_pdf(col_x: f32, col_width: f32, text: &str, font_size: f32, align: TextAlign) -> f32 {
    let text_w = estimate_text_width_pt(text, font_size);
    let inner_w = (col_width - 2.0 * CELL_PADDING_X_PT).max(0.0);
    match align {
        TextAlign::Left => col_x + CELL_PADDING_X_PT,
        TextAlign::Center => col_x + CELL_PADDING_X_PT + ((inner_w - text_w) * 0.5).max(0.0),
        TextAlign::Right => col_x + col_width - CELL_PADDING_X_PT - text_w.min(inner_w),
    }
}

fn emit_pdf_text(stream: &mut String, font_key: &str, font_size: f32, x: f32, y: f32, text: &str) {
    if text == MEMBER_CHECKMARK {
        // ZapfDingbats byte 0x34 ('4') renders a crisp checkmark glyph.
        let _ = writeln!(
            stream,
            "BT /F3 {font_size:.2} Tf {x:.2} {y:.2} Td (4) Tj ET"
        );
    } else if !text.is_empty() {
        let escaped = pdf_escape_winansi(text);
        let _ = writeln!(
            stream,
            "BT /{font_key} {font_size:.2} Tf {x:.2} {y:.2} Td ({escaped}) Tj ET"
        );
    }
}

fn pdf_rgb_fill((r, g, b): (u8, u8, u8)) -> String {
    format!(
        "{:.2} {:.2} {:.2} rg",
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0
    )
}

fn build_page_content_stream(page: &ReportPage, spec: PageSpec) -> String {
    let mut s = String::with_capacity(4096);
    let left = spec.margin_pt;
    let right = spec.width_pt - spec.margin_pt;
    let top = spec.height_pt - spec.margin_pt;
    let table_width: f32 = page.columns.iter().map(|c| c.width_pt).sum();

    // Title
    s.push_str("0 0 0 rg\n");
    let title_y = top - TITLE_FONT_SIZE_PT;
    emit_pdf_text(&mut s, "F2", TITLE_FONT_SIZE_PT, left, title_y, &page.title);

    // Optional active filter summary block between title and table column headers
    if !page.filter_lines.is_empty() {
        s.push_str("0.25 0.25 0.25 rg\n");
        let filter_top = top - TITLE_BLOCK_HEIGHT_PT;
        for (line_idx, line) in page.filter_lines.iter().enumerate() {
            let y = filter_top - FILTER_FONT_SIZE_PT - (line_idx as f32) * FILTER_LINE_HEIGHT_PT;
            emit_pdf_text(&mut s, "F1", FILTER_FONT_SIZE_PT, left, y, line);
        }
    }

    // Column header band
    let header_top = top - TITLE_BLOCK_HEIGHT_PT - page.filter_block_height_pt;
    let header_bottom = header_top - page.header_height_pt;
    let header_fill = pdf_rgb_fill(HEADER_TOTALS_FILL_RGB);
    let _ = writeln!(
        s,
        "{header_fill} {left:.2} {header_bottom:.2} {table_width:.2} {:.2} re f",
        page.header_height_pt
    );
    let _ = writeln!(
        s,
        "0.25 0.25 0.25 RG 0.75 w {left:.2} {header_top:.2} m {:.2} {header_top:.2} l S",
        left + table_width
    );
    let _ = writeln!(
        s,
        "0.25 0.25 0.25 RG 0.75 w {left:.2} {header_bottom:.2} m {:.2} {header_bottom:.2} l S",
        left + table_width
    );

    s.push_str("0 0 0 rg\n");
    let mut col_x = left;
    for (col, lines) in page.columns.iter().zip(page.wrapped_headers.iter()) {
        for (line_idx, line) in lines.iter().enumerate() {
            let y = header_top
                - HEADER_PADDING_Y_PT
                - HEADER_FONT_SIZE_PT
                - (line_idx as f32) * HEADER_LINE_HEIGHT_PT;
            let x = aligned_x_pdf(col_x, col.width_pt, line, HEADER_FONT_SIZE_PT, col.align);
            if let Some(arrow_ch) = line.chars().last().filter(|c| *c == '▲' || *c == '▼') {
                let text_part = &line[..line.len() - arrow_ch.len_utf8()];
                emit_pdf_text(&mut s, "F2", HEADER_FONT_SIZE_PT, x, y, text_part);
                let arrow_x = x + estimate_text_width_pt(text_part, HEADER_FONT_SIZE_PT);
                let avail_w = estimate_char_width_pt(arrow_ch, HEADER_FONT_SIZE_PT);
                let tri_w = HEADER_FONT_SIZE_PT * 0.55;
                let tri_h = HEADER_FONT_SIZE_PT * 0.50;
                let tri_left = arrow_x + (avail_w - tri_w) * 0.5;
                let tri_right = tri_left + tri_w;
                let tri_mid = tri_left + tri_w * 0.5;
                let tri_bottom = y + HEADER_FONT_SIZE_PT * 0.08;
                let tri_top = tri_bottom + tri_h;
                if arrow_ch == '▲' {
                    let _ = writeln!(
                        s,
                        "{tri_left:.2} {tri_bottom:.2} m {tri_right:.2} {tri_bottom:.2} l {tri_mid:.2} {tri_top:.2} l f"
                    );
                } else {
                    let _ = writeln!(
                        s,
                        "{tri_left:.2} {tri_top:.2} m {tri_right:.2} {tri_top:.2} l {tri_mid:.2} {tri_bottom:.2} l f"
                    );
                }
            } else {
                emit_pdf_text(&mut s, "F2", HEADER_FONT_SIZE_PT, x, y, line);
            }
        }
        col_x += col.width_pt;
    }

    // Body and totals rows
    let mut cursor_y = header_bottom;
    for (row_idx, row) in page.rows.iter().enumerate() {
        let row_bottom = cursor_y - row.height_pt;
        if let Some(fill_rgb) = row_fill_rgb(row_idx, row.is_totals) {
            let fill = pdf_rgb_fill(fill_rgb);
            let _ = writeln!(
                s,
                "{fill} {left:.2} {row_bottom:.2} {table_width:.2} {:.2} re f",
                row.height_pt
            );
        }
        if row.is_totals {
            let _ = writeln!(
                s,
                "0.15 0.15 0.15 RG 1.0 w {left:.2} {cursor_y:.2} m {:.2} {cursor_y:.2} l S",
                left + table_width
            );
        }

        s.push_str("0 0 0 rg\n");
        let font_key = if row.is_totals { "F2" } else { "F1" };
        let mut x_pos = left;
        for (col, lines) in page.columns.iter().zip(row.cells.iter()) {
            for (line_idx, line) in lines.iter().enumerate() {
                let y = cursor_y
                    - BODY_PADDING_Y_PT
                    - BODY_FONT_SIZE_PT
                    - (line_idx as f32) * BODY_LINE_HEIGHT_PT;
                let x = aligned_x_pdf(x_pos, col.width_pt, line, BODY_FONT_SIZE_PT, col.align);
                emit_pdf_text(&mut s, font_key, BODY_FONT_SIZE_PT, x, y, line);
            }
            x_pos += col.width_pt;
        }

        let line_width = if row.is_totals { 0.8 } else { 0.35 };
        let gray = if row.is_totals { 0.25 } else { 0.78 };
        let _ = writeln!(
            s,
            "{gray:.2} {gray:.2} {gray:.2} RG {line_width:.2} w {left:.2} {row_bottom:.2} m {:.2} {row_bottom:.2} l S",
            left + table_width
        );
        cursor_y = row_bottom;
    }

    // Footer rule and three-part footer
    let footer_rule_y = spec.margin_pt + FOOTER_AREA_HEIGHT_PT - 4.0;
    let footer_text_y = spec.margin_pt + 4.0;
    let _ = writeln!(
        s,
        "0.6 0.6 0.6 RG 0.5 w {left:.2} {footer_rule_y:.2} m {right:.2} {footer_rule_y:.2} l S"
    );
    s.push_str("0.2 0.2 0.2 rg\n");
    if !page.footer_left.is_empty() {
        emit_pdf_text(
            &mut s,
            "F1",
            FOOTER_FONT_SIZE_PT,
            left,
            footer_text_y,
            &page.footer_left,
        );
    }
    let center_w = estimate_text_width_pt(&page.footer_center, FOOTER_FONT_SIZE_PT);
    let center_x = (spec.width_pt - center_w) * 0.5;
    emit_pdf_text(
        &mut s,
        "F1",
        FOOTER_FONT_SIZE_PT,
        center_x,
        footer_text_y,
        &page.footer_center,
    );
    let right_w = estimate_text_width_pt(&page.footer_right, FOOTER_FONT_SIZE_PT);
    let right_x = right - right_w;
    emit_pdf_text(
        &mut s,
        "F1",
        FOOTER_FONT_SIZE_PT,
        right_x,
        footer_text_y,
        &page.footer_right,
    );

    s
}

/// Renders a `PaginatedReport` into a standalone PDF 1.4 byte vector.
pub fn render_report_pdf(report: &PaginatedReport) -> Vec<u8> {
    let mut pdf = Vec::<u8>::new();
    let mut offsets: Vec<usize> = vec![0];

    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let push_obj = |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, id: usize, body: &[u8]| {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    };

    let page_count = report.pages.len();
    let page_ids: Vec<usize> = (0..page_count).map(|i| 6 + i * 2).collect();

    // 1: Catalog, 2: Pages, 3..=5: Fonts
    push_obj(
        &mut pdf,
        &mut offsets,
        1,
        b"<< /Type /Catalog /Pages 2 0 R >>",
    );

    let kids = page_ids
        .iter()
        .map(|id| format!("{id} 0 R"))
        .collect::<Vec<_>>()
        .join(" ");
    let pages_body = format!("<< /Type /Pages /Kids [{kids}] /Count {page_count} >>");
    push_obj(&mut pdf, &mut offsets, 2, pages_body.as_bytes());

    push_obj(
        &mut pdf,
        &mut offsets,
        3,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        4,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        5,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /ZapfDingbats >>",
    );

    let spec = report.page_spec;
    for (idx, page) in report.pages.iter().enumerate() {
        let page_id = 6 + idx * 2;
        let content_id = page_id + 1;
        let stream = build_page_content_stream(page, spec);
        let page_body = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] \
             /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R >> >> \
             /Contents {content_id} 0 R >>",
            spec.width_pt, spec.height_pt
        );
        push_obj(&mut pdf, &mut offsets, page_id, page_body.as_bytes());

        let content_body = format!("<< /Length {} >>\nstream\n{stream}endstream", stream.len());
        push_obj(&mut pdf, &mut offsets, content_id, content_body.as_bytes());
    }

    let xref_offset = pdf.len();
    let total_objects = offsets.len();
    pdf.extend_from_slice(format!("xref\n0 {total_objects}\n").as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {total_objects} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n"
        )
        .as_bytes(),
    );

    pdf
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registration::{Person, TShirtOrder, TShirtSize, Vehicle, VendorBooth};

    fn sample_config() -> ShowConfig {
        ShowConfig {
            info: crate::registration::ShowInfo {
                show_name: Some("Spring Classic".to_string()),
                start_date: Some("2026-05-15".to_string()),
                end_date: Some("2026-05-17".to_string()),
            },
            prices: crate::registration::ShowPrices::default(),
        }
    }

    fn person(
        id: i64,
        first: &str,
        last: &str,
        is_member: bool,
        phone: Option<&str>,
        email: Option<&str>,
        paid_cents: i64,
    ) -> Person {
        Person {
            id,
            first_name: first.to_string(),
            last_name: last.to_string(),
            street_address: "100 Main St".to_string(),
            city: "Springfield".to_string(),
            state: "IL".to_string(),
            zip: "62701".to_string(),
            phone: phone.map(str::to_string),
            email: email.map(str::to_string),
            is_club_member: is_member,
            fees_paid_cents: paid_cents,
        }
    }

    #[test]
    fn column_widths_sum_to_printable_letter_width() {
        let expected = PageSpec::US_LETTER_PORTRAIT.content_width_pt();
        for kind in ReportKind::ALL {
            let sum: f32 = kind.columns().iter().map(|c| c.width_pt).sum();
            assert!(
                (sum - expected).abs() < 0.01,
                "report {:?} width sum {sum} != {expected}",
                kind
            );
            assert_eq!(ReportKind::from_index(kind.index()), Some(kind));
            assert_eq!(ReportKind::from_title(kind.title()), Some(kind));
        }
    }

    #[test]
    fn timestamp_and_show_footer_formatting() {
        let cases = [
            (0, 5, "05/15/2026 12:05 AM"),
            (9, 5, "05/15/2026 9:05 AM"),
            (12, 0, "05/15/2026 12:00 PM"),
            (20, 11, "05/15/2026 8:11 PM"),
        ];
        for (hour, minute, expected) in cases {
            let dt = LocalDateTime {
                year: 2026,
                month: 5,
                day: 15,
                hour,
                minute,
            };
            assert_eq!(dt.format_report_timestamp(), expected);
        }

        let both_diff = sample_config();
        assert_eq!(
            format_show_footer(&both_diff),
            "Spring Classic (05/15/2026 - 05/17/2026)"
        );

        let same_day = ShowConfig {
            info: crate::registration::ShowInfo {
                end_date: Some("2026-05-15".to_string()),
                ..sample_config().info
            },
            ..sample_config()
        };
        assert_eq!(format_show_footer(&same_day), "Spring Classic (05/15/2026)");

        let name_only = ShowConfig {
            info: crate::registration::ShowInfo {
                start_date: None,
                end_date: None,
                ..sample_config().info
            },
            ..sample_config()
        };
        assert_eq!(format_show_footer(&name_only), "Spring Classic");

        let dates_only = ShowConfig {
            info: crate::registration::ShowInfo {
                show_name: None,
                ..sample_config().info
            },
            ..sample_config()
        };
        assert_eq!(format_show_footer(&dates_only), "05/15/2026 - 05/17/2026");

        let empty = ShowConfig::default();
        assert_eq!(format_show_footer(&empty), "");
    }

    #[test]
    fn empty_database_returns_none_for_all_reports() {
        let dt = LocalDateTime {
            year: 2026,
            month: 12,
            day: 28,
            hour: 20,
            minute: 11,
        };
        for kind in ReportKind::ALL {
            assert_eq!(
                build_report_table(kind, &ShowConfig::default(), &[], dt),
                None
            );
        }
    }

    #[test]
    fn owners_vehicles_vendors_and_tshirts_build_accurately() {
        let regs = vec![
            PersonRegistration {
                person: person(1, "Bob", "Adams", false, Some("5552223333"), None, 1000),
                vehicles: vec![
                    Vehicle {
                        id: 1,
                        person_id: 1,
                        car_number: 12,
                        year: 1970,
                        make: "Dodge".to_string(),
                        model: "Charger".to_string(),
                        is_featured: true,
                    },
                    Vehicle {
                        id: 2,
                        person_id: 1,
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
                        person_id: 1,
                        quantity: 2,
                        company_name: Some("Bob's Parts".to_string()),
                        description: "Parts".to_string(),
                    },
                    VendorBooth {
                        id: 2,
                        person_id: 1,
                        quantity: 1,
                        company_name: None,
                        description: "Tools".to_string(),
                    },
                ],
                tshirt_orders: vec![TShirtOrder {
                    person_id: 1,
                    size: TShirtSize::M,
                    quantity: 2,
                }],
                fees_due_cents: 2500,
                refund_due_cents: 0,
            },
            PersonRegistration {
                person: person(
                    2,
                    "Carol",
                    "Adams",
                    true,
                    None,
                    Some("carol@example.com"),
                    5000,
                ),
                vehicles: vec![Vehicle {
                    id: 3,
                    person_id: 2,
                    car_number: 10,
                    year: 1957,
                    make: "Chevy".to_string(),
                    model: "Bel Air".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![],
                tshirt_orders: vec![TShirtOrder {
                    person_id: 2,
                    size: TShirtSize::XXXL,
                    quantity: 3,
                }],
                fees_due_cents: 4000,
                refund_due_cents: 1000,
            },
        ];

        let dt = LocalDateTime {
            year: 2026,
            month: 12,
            day: 28,
            hour: 20,
            minute: 11,
        };
        let cfg = sample_config();

        let owners = build_report_table(ReportKind::RegisteredOwners, &cfg, &regs, dt).unwrap();
        assert_eq!(owners.rows.len(), 2);
        assert_eq!(owners.rows[0][0], "Adams, Bob");
        assert_eq!(owners.rows[0][1], "");
        assert_eq!(owners.rows[0][2], "555-222-3333");
        assert_eq!(owners.rows[0][4], "2, 12");
        assert_eq!(owners.rows[0][5], "$15");
        assert_eq!(owners.rows[1][0], "Adams, Carol");
        assert_eq!(owners.rows[1][1], "✓");
        assert_eq!(owners.rows[1][5], "($10)");
        assert_eq!(
            owners.totals_row,
            vec!["Total (2)", "1", "", "", "3 vehicles", "$5"]
        );

        let vehicles = build_report_table(ReportKind::RegisteredVehicles, &cfg, &regs, dt).unwrap();
        assert_eq!(vehicles.rows.len(), 3);
        assert_eq!(vehicles.rows[0][0], "2");
        assert_eq!(vehicles.rows[0][5], "");
        assert_eq!(vehicles.rows[0][6], "");
        assert_eq!(vehicles.rows[0][7], "555-222-3333");
        assert_eq!(vehicles.rows[1][0], "10");
        assert_eq!(vehicles.rows[1][5], "");
        assert_eq!(vehicles.rows[1][6], "✓");
        assert_eq!(vehicles.rows[1][7], "");
        assert_eq!(vehicles.rows[2][0], "12");
        assert_eq!(vehicles.rows[2][5], "✓");
        assert_eq!(
            vehicles.totals_row,
            vec!["Total", "", "3 vehicles", "", "", "1", "1", ""]
        );

        let vehicles_desc = build_report_table_sorted(
            &cfg,
            &regs,
            dt,
            ReportSort::Vehicles(VehiclesSortColumn::CarNumber, SortDirection::Descending),
        )
        .unwrap();
        assert_eq!(
            vehicles_desc
                .rows
                .iter()
                .map(|r| r[0].as_str())
                .collect::<Vec<_>>(),
            vec!["12", "10", "2"]
        );

        let vendors = build_report_table(ReportKind::RegisteredVendors, &cfg, &regs, dt).unwrap();
        assert_eq!(vendors.rows.len(), 2);
        assert_eq!(vendors.rows[0][2], "555-222-3333");
        assert_eq!(vendors.rows[0][5], "$15");
        assert_eq!(vendors.rows[1][5], "$15");
        // Bob Adams has 2 booth rows, so Amt Due ($15) is counted only once.
        assert_eq!(
            vendors.totals_row,
            vec!["Total (2)", "", "", "3", "", "$15"]
        );

        let shirts = build_report_table(ReportKind::TShirtsOrdered, &cfg, &regs, dt).unwrap();
        assert_eq!(shirts.rows.len(), 2);
        assert_eq!(shirts.rows[0][3], "2"); // M
        assert_eq!(shirts.rows[0][2], "-"); // S
        assert_eq!(shirts.rows[0][8], "$15");
        assert_eq!(shirts.rows[1][7], "3"); // XXXL
        assert_eq!(shirts.rows[1][8], "($10)");
        assert_eq!(
            shirts.totals_row,
            vec!["Total (2)", "", "-", "2", "-", "-", "-", "3", "$5"]
        );

        let paginated = paginate_report(&owners, PageSpec::US_LETTER_PORTRAIT);
        assert_eq!(paginated.pages.len(), 1);
        assert_eq!(paginated.pages[0].footer_center, "1/1");
        assert_eq!(paginated.pages[0].footer_right, "12/28/2026 8:11 PM");

        let pdf = render_report_pdf(&paginated);
        assert!(pdf.starts_with(b"%PDF-1.4\n"));
        let pdf_str = String::from_utf8_lossy(&pdf);
        assert!(pdf_str.contains("/MediaBox [0 0 612.00 792.00]"));
        assert!(pdf_str.contains("Registered Owners"));
        assert!(pdf_str.contains("%%EOF"));
    }

    #[test]
    fn wrap_text_preserves_long_tokens_and_words() {
        let wrapped = wrap_text("supercalifragilisticexpialidocious", 40.0, 8.0);
        assert!(wrapped.len() > 1);
        assert_eq!(wrapped.concat(), "supercalifragilisticexpialidocious");

        let phrase = "Custom handmade wooden car models and vintage decals";
        let wrapped_phrase = wrap_text(phrase, 80.0, 8.0);
        assert!(wrapped_phrase.len() > 1);
        assert_eq!(wrapped_phrase.join(" "), phrase);
    }

    #[test]
    fn row_fill_rgb_alternates_per_page_and_highlights_totals() {
        assert_eq!(row_fill_rgb(0, false), None);
        assert_eq!(row_fill_rgb(1, false), Some(DATA_ROW_ALT_FILL_RGB));
        assert_eq!(row_fill_rgb(2, false), None);
        assert_eq!(row_fill_rgb(3, false), Some(DATA_ROW_ALT_FILL_RGB));
        assert_eq!(row_fill_rgb(0, true), Some(HEADER_TOTALS_FILL_RGB));
        assert_eq!(row_fill_rgb(1, true), Some(HEADER_TOTALS_FILL_RGB));
        assert_eq!(row_fill_rgb(2, true), Some(HEADER_TOTALS_FILL_RGB));
        assert_eq!(pdf_rgb_fill(HEADER_TOTALS_FILL_RGB), "0.92 0.92 0.92 rg");
        assert_eq!(pdf_rgb_fill(DATA_ROW_ALT_FILL_RGB), "0.95 0.95 0.95 rg");
    }

    #[test]
    fn pdf_content_stream_emits_header_alt_data_and_totals_fills() {
        let dt = LocalDateTime {
            year: 2026,
            month: 5,
            day: 15,
            hour: 9,
            minute: 5,
        };
        let regs: Vec<PersonRegistration> = (1..=60)
            .map(|i| PersonRegistration {
                person: person(
                    i,
                    "Owner",
                    &format!("{i:03}"),
                    i % 2 == 0,
                    Some("5551234567"),
                    None,
                    0,
                ),
                vehicles: vec![Vehicle {
                    id: i,
                    person_id: i,
                    car_number: i,
                    year: 1970,
                    make: "Ford".to_string(),
                    model: "Mustang".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![],
                tshirt_orders: vec![],
                fees_due_cents: 0,
                refund_due_cents: 0,
            })
            .collect();

        let table = build_report_table(ReportKind::RegisteredVehicles, &sample_config(), &regs, dt)
            .expect("non-empty vehicle report");
        let paginated = paginate_report(&table, PageSpec::US_LETTER_PORTRAIT);
        assert!(paginated.pages.len() > 1);

        for page in &paginated.pages {
            let stream = build_page_content_stream(page, paginated.page_spec);
            let fill_lines: Vec<&str> = stream.lines().filter(|l| l.ends_with(" re f")).collect();
            let expected_count = 1 + page
                .rows
                .iter()
                .enumerate()
                .filter(|(idx, row)| row_fill_rgb(*idx, row.is_totals).is_some())
                .count();
            assert_eq!(fill_lines.len(), expected_count);
            assert!(fill_lines[0].starts_with("0.92 0.92 0.92 rg "));
            if page.rows.last().is_some_and(|r| r.is_totals) {
                assert!(fill_lines.last().unwrap().starts_with("0.92 0.92 0.92 rg "));
            }
            if page.rows.len() > 1 && !page.rows[1].is_totals {
                assert!(fill_lines[1].starts_with("0.95 0.95 0.95 rg "));
            }
        }
    }

    #[test]
    fn filtered_report_repeats_header_wraps_and_updates_totals_and_pdf() {
        use crate::view_tables::{YearRangeFilter, YesNoFilter};

        let dt = LocalDateTime {
            year: 2026,
            month: 5,
            day: 15,
            hour: 9,
            minute: 5,
        };
        let regs: Vec<PersonRegistration> = (1..=120)
            .map(|i| PersonRegistration {
                person: person(
                    i,
                    "Owner",
                    &format!("{i:03}"),
                    i % 2 == 0,
                    Some("5551234567"),
                    None,
                    0,
                ),
                vehicles: vec![Vehicle {
                    id: i,
                    person_id: i,
                    car_number: i,
                    year: 1960 + (i % 20),
                    make: format!("VeryLongMakeNameNumber{}", i % 15),
                    model: "Mustang".to_string(),
                    is_featured: i % 3 == 0,
                }],
                vendor_booths: vec![],
                tshirt_orders: vec![],
                fees_due_cents: 0,
                refund_due_cents: 0,
            })
            .collect();

        let mut filter = VehiclesFilter {
            member: YesNoFilter::Yes,
            year: YearRangeFilter {
                min: Some(1960),
                max: Some(1979),
            },
            ..VehiclesFilter::default()
        };
        for i in 0..15 {
            filter
                .make
                .set_selected(&format!("VeryLongMakeNameNumber{i}"), true);
        }

        let table = build_report_table_sorted_filtered(
            &sample_config(),
            &regs,
            dt,
            ReportSort::Vehicles(VehiclesSortColumn::CarNumber, SortDirection::Ascending),
            &ReportFilter::Vehicles(filter),
        )
        .expect("filtered report");
        assert_eq!(table.rows.len(), 60);
        assert_eq!(table.totals_row[2], "60 vehicles");
        let summary = table.filter_summary.clone().expect("filter summary");
        assert!(summary.starts_with("Filter applied \u{2013} "));

        let paginated = paginate_report(&table, PageSpec::US_LETTER_PORTRAIT);
        assert!(paginated.pages.len() > 1);
        for page in &paginated.pages {
            assert!(
                page.filter_lines.len() >= 2,
                "expected wrapped filter lines"
            );
            assert_eq!(page.filter_lines.join(" "), summary);
            assert!(page.filter_block_height_pt > 0.0);
        }

        let pdf = render_report_pdf(&paginated);
        let pdf_str = String::from_utf8_lossy(&pdf);
        assert!(pdf_str.contains("Filter applied \\226 "));
    }

    #[test]
    fn pdf_header_renders_vector_sort_triangle_without_question_mark() {
        let dt = LocalDateTime {
            year: 2026,
            month: 12,
            day: 28,
            hour: 20,
            minute: 11,
        };
        let regs = vec![PersonRegistration {
            person: person(
                1,
                "Alice",
                "Adams",
                true,
                Some("5551112222"),
                Some("alice@example.com"),
                1500,
            ),
            vehicles: vec![Vehicle {
                id: 1,
                person_id: 1,
                car_number: 1,
                year: 1965,
                make: "Ford".to_string(),
                model: "Mustang".to_string(),
                is_featured: true,
            }],
            vendor_booths: vec![],
            tshirt_orders: vec![],
            fees_due_cents: 1500,
            refund_due_cents: 0,
        }];

        for dir in [SortDirection::Ascending, SortDirection::Descending] {
            let table = build_report_table_sorted(
                &sample_config(),
                &regs,
                dt,
                ReportSort::Owners(OwnersSortColumn::Name, dir),
            )
            .unwrap();
            let paginated = paginate_report(&table, PageSpec::US_LETTER_PORTRAIT);
            assert_eq!(paginated.pages[0].sort_column_index, 0);
            assert_eq!(paginated.pages[0].sort_direction, dir);
            assert_eq!(
                paginated.pages[0].wrapped_headers[0].join(" "),
                format!("Name {}", dir.arrow())
            );
            let stream = build_page_content_stream(&paginated.pages[0], paginated.page_spec);
            assert!(
                stream.contains(" l f\n"),
                "expected vector triangle path in PDF header stream for {dir:?}"
            );
            assert!(
                !stream.contains('?'),
                "unexpected '?' replacement character in PDF header stream for {dir:?}"
            );
        }
    }
}
