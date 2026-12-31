use car_show_register::dialogs::csv_file_filters;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then(
    "the CSV file save dialog shall have been invoked with CSV filters and default filename \"{name}\""
)]
fn csv_dlg_called(app: &AppWorld, name: String) {
    let calls = app.dialogs.csv_save_calls.borrow();
    assert_eq!(
        calls.len(),
        1,
        "expected exactly 1 CSV save dialog invocation, got {calls:?}"
    );
    assert_eq!(calls[0].filters, csv_file_filters());
    assert_eq!(calls[0].default_file_name, name);
}
