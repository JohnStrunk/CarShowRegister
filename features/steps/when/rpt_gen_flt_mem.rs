use car_show_register::registration::{get_show_config, list_people};
use car_show_register::reports::{
    PageSpec, ReportFilter, ReportKind, build_report_table_sorted_filtered, paginate_report,
};
use car_show_register::storage::ShowDatabase;
use car_show_register::view_tables::{VehiclesFilter, YesNoFilter};
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::report_helper::parse_report_datetime;

#[when("the \"{title}\" report is generated at \"{dt}\" filtered by member \"{value}\"")]
fn rpt_gen_flt_mem(app: &mut AppWorld, title: String, dt: String, value: String) {
    let db_path = app.existing_file.as_ref().expect("seeded db path");
    let db = ShowDatabase::open_existing(db_path).expect("open seeded db");
    let config = get_show_config(&db).expect("load show config");
    let regs = list_people(&db).expect("load registrations");
    let kind = ReportKind::from_title(&title).unwrap_or_else(|| panic!("unknown report '{title}'"));
    let generated_at = parse_report_datetime(&dt);
    let member_filter = match value.as_str() {
        "Yes" => YesNoFilter::Yes,
        "No" => YesNoFilter::No,
        other => panic!("unexpected Yes/No filter '{other}'"),
    };
    let filter = match kind {
        ReportKind::RegisteredVehicles => ReportFilter::Vehicles(VehiclesFilter {
            member: member_filter,
            ..VehiclesFilter::default()
        }),
        other => panic!("report '{other:?}' not supported in member filter step"),
    };
    let table = build_report_table_sorted_filtered(
        &config,
        &regs,
        generated_at,
        kind.default_sort(),
        &filter,
    )
    .unwrap_or_else(|| panic!("expected non-empty filtered report '{title}'"));
    app.last_report = Some(paginate_report(&table, PageSpec::US_LETTER_PORTRAIT));
}
