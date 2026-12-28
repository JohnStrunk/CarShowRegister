use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the next car number shall be displayed read-only as \"{expected}\"")]
fn next_car_ro_val(app: &AppWorld, expected: String) {
    let window = app.window();
    assert_eq!(
        window.get_config_next_car_number().as_str(),
        expected,
        "expected next car number '{expected}', got '{}'",
        window.get_config_next_car_number()
    );
    assert!(
        ElementHandle::find_by_accessible_label(window, "Next Car Number")
            .next()
            .is_some(),
        "expected read-only Next Car Number display element"
    );
}
