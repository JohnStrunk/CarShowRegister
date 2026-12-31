use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the CSV file save dialog shall not have been invoked")]
fn csv_dlg_not_call(app: &AppWorld) {
    let calls = app.dialogs.csv_save_calls.borrow();
    assert!(
        calls.is_empty(),
        "expected CSV save dialog not to be invoked, got {calls:?}"
    );
}
