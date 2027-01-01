use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("opening a URL in the browser fails with \"{reason}\"")]
fn url_open_fails(app: &mut AppWorld, reason: String) {
    *app.dialogs.next_open_url_result.borrow_mut() = Err(reason);
}
