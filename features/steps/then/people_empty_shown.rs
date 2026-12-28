use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;
use slint::ComponentHandle;

use crate::steps::app_world::AppWorld;

#[then("the People table shall show \"{message}\" centered in the empty body")]
fn people_empty_shown(app: &AppWorld, message: String) {
    let window = app.window();
    let el = ElementHandle::find_by_accessible_label(window, &message)
        .next()
        .unwrap_or_else(|| panic!("missing empty-state message '{message}'"));
    assert_eq!(window.get_people_empty_message().as_str(), message);
    let header = ElementHandle::find_by_accessible_label(window, "Name")
        .next()
        .expect("missing 'Name' header");
    assert!(
        el.absolute_position().y > header.absolute_position().y,
        "expected empty-state message below column headers"
    );
    let msg_center_x = el.absolute_position().x + el.size().width / 2.0;
    let window_center_x = window.window().size().width as f32 / 2.0;
    assert!(
        (msg_center_x - window_center_x).abs() <= 40.0,
        "expected empty-state message horizontally centered (msg_center_x={msg_center_x}, window_center_x={window_center_x})"
    );
}
