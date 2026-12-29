use car_show_register::registration::{get_show_config, list_people};
use car_show_register::reports::{PageSpec, ReportKind, build_report_table, paginate_report};
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::report_helper::parse_report_datetime;

#[when("the \"{title}\" report is generated at \"{dt}\"")]
fn rpt_generate(app: &mut AppWorld, title: String, dt: String) {
    let db_path = app.existing_file.as_ref().expect("seeded db path");
    let db = ShowDatabase::open_existing(db_path).expect("open seeded db");
    let config = get_show_config(&db).expect("load show config");
    let regs = list_people(&db).expect("load registrations");
    let kind = ReportKind::from_title(&title).unwrap_or_else(|| panic!("unknown report '{title}'"));
    let generated_at = parse_report_datetime(&dt);
    let table = build_report_table(kind, &config, &regs, generated_at)
        .unwrap_or_else(|| panic!("expected non-empty report '{title}'"));
    app.last_report = Some(paginate_report(&table, PageSpec::US_LETTER_PORTRAIT));
}
