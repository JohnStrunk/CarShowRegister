use car_show_register::dialogs::csv_file_filters;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the CSV file open dialog shall have been invoked with CSV filters")]
fn imp_dlg_called(app: &AppWorld) {
    let calls = app.dialogs.csv_open_calls.borrow();
    assert_eq!(
        calls.len(),
        1,
        "expected exactly 1 CSV open dialog invocation, got {calls:?}"
    );
    assert_eq!(calls[0], csv_file_filters());
}
