use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("an informational dialog shall display \"{msg}\"")]
fn rpt_info_shown(app: &AppWorld, msg: String) {
    let msgs = app.dialogs.info_messages.borrow();
    assert_eq!(
        msgs.as_slice(),
        &[msg],
        "expected informational dialog message"
    );
}
