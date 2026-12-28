use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::is_button_enabled;

#[then("the \"{label}\" button shall be disabled")]
fn btn_disabled(app: &AppWorld, label: String) {
    assert!(
        !is_button_enabled(app.window(), &label),
        "expected '{label}' button to be disabled"
    );
}
