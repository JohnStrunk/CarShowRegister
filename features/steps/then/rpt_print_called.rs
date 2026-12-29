use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the native print dialog shall have been invoked with report \"{title}\"")]
fn rpt_print_called(app: &AppWorld, title: String) {
    let printed = app.dialogs.printed_reports.borrow();
    assert_eq!(
        printed.len(),
        1,
        "expected 1 print invocation, got {}",
        printed.len()
    );
    assert_eq!(printed[0].title, title);
}
