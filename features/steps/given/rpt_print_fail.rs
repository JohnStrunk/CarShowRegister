use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("the native print service will fail with \"{msg}\"")]
fn rpt_print_fail(app: &mut AppWorld, msg: String) {
    *app.dialogs.next_print_result.borrow_mut() = Err(msg);
}
