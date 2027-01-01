use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("the CSV open dialog will be canceled")]
fn csv_open_cancel(app: &AppWorld) {
    *app.dialogs.next_csv_open.borrow_mut() = None;
}
