use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the native print dialog shall not have been invoked")]
fn rpt_print_not_called(app: &AppWorld) {
    let printed = app.dialogs.printed_reports.borrow();
    assert!(
        printed.is_empty(),
        "expected no print invocations, got {}",
        printed.len()
    );
}
