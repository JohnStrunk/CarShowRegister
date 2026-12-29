use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("no informational dialog shall have been displayed")]
fn rpt_no_info(app: &AppWorld) {
    let msgs = app.dialogs.info_messages.borrow();
    assert!(
        msgs.is_empty(),
        "expected no informational dialogs, got {msgs:?}"
    );
}
