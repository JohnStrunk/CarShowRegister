use car_show_register::reports::ReportKind;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::report_helper::run_report_kind_proptest;

#[when("the \"{title}\" report is property-tested across random registrations")]
fn rpt_prop_kind(app: &mut AppWorld, title: String) {
    let kind = ReportKind::from_title(&title).unwrap_or_else(|| panic!("unknown report '{title}'"));
    app.prop_failures = run_report_kind_proptest(kind);
}
