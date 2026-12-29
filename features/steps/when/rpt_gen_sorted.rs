use car_show_register::people_table::SortDirection;
use car_show_register::registration::{get_show_config, list_people};
use car_show_register::reports::{
    PageSpec, ReportKind, ReportSort, build_report_table_sorted, paginate_report,
};
use car_show_register::storage::ShowDatabase;
use car_show_register::view_tables::{
    OwnersSortColumn, TShirtsSortColumn, VehiclesSortColumn, VendorsSortColumn,
};
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::report_helper::parse_report_datetime;

fn find_sort(kind: ReportKind, column: &str, direction: SortDirection) -> ReportSort {
    match kind {
        ReportKind::RegisteredOwners => OwnersSortColumn::ALL
            .into_iter()
            .find(|c| c.label() == column)
            .map(|c| ReportSort::Owners(c, direction))
            .unwrap_or_else(|| panic!("unknown Owners column '{column}'")),
        ReportKind::RegisteredVehicles => VehiclesSortColumn::ALL
            .into_iter()
            .find(|c| c.label() == column)
            .map(|c| ReportSort::Vehicles(c, direction))
            .unwrap_or_else(|| panic!("unknown Vehicles column '{column}'")),
        ReportKind::RegisteredVendors => VendorsSortColumn::ALL
            .into_iter()
            .find(|c| c.label() == column)
            .map(|c| ReportSort::Vendors(c, direction))
            .unwrap_or_else(|| panic!("unknown Vendors column '{column}'")),
        ReportKind::TShirtsOrdered => TShirtsSortColumn::ALL
            .into_iter()
            .find(|c| c.label() == column)
            .map(|c| ReportSort::Shirts(c, direction))
            .unwrap_or_else(|| panic!("unknown Shirts column '{column}'")),
    }
}

#[when("the \"{title}\" report is generated at \"{dt}\" sorted by \"{column}\" descending")]
fn rpt_gen_sorted(app: &mut AppWorld, title: String, dt: String, column: String) {
    let db_path = app.existing_file.as_ref().expect("seeded db path");
    let db = ShowDatabase::open_existing(db_path).expect("open seeded db");
    let config = get_show_config(&db).expect("load show config");
    let regs = list_people(&db).expect("load registrations");
    let kind = ReportKind::from_title(&title).unwrap_or_else(|| panic!("unknown report '{title}'"));
    let generated_at = parse_report_datetime(&dt);
    let sort = find_sort(kind, &column, SortDirection::Descending);
    let table = build_report_table_sorted(&config, &regs, generated_at, sort)
        .unwrap_or_else(|| panic!("expected non-empty sorted report '{title}'"));
    app.last_report = Some(paginate_report(&table, PageSpec::US_LETTER_PORTRAIT));
}
