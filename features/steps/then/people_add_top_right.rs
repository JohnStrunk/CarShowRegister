use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;
use slint::ComponentHandle;

use crate::steps::app_world::AppWorld;

#[then("the \"Add Person...\" button shall be positioned in the top-right above the table")]
fn people_add_top_right(app: &AppWorld) {
    let window = app.window();
    let btn = ElementHandle::find_by_accessible_label(window, "Add Person...")
        .next()
        .expect("missing 'Add Person...' button");
    let header = ElementHandle::find_by_accessible_label(window, "Name")
        .next()
        .expect("missing 'Name' header");
    let due_header = ElementHandle::find_by_accessible_label(window, "Due")
        .next()
        .expect("missing 'Due' header");
    let btn_pos = btn.absolute_position();
    let btn_right = btn_pos.x + btn.size().width;
    let win_width = window.window().size().width as f32;
    assert!(
        btn_pos.y + btn.size().height <= header.absolute_position().y + 1.0,
        "expected 'Add Person...' above the table header"
    );
    assert!(
        btn_pos.x > win_width / 2.0 && btn_right >= due_header.absolute_position().x,
        "expected 'Add Person...' in the top-right corner (btn_x={}, btn_right={}, win_width={})",
        btn_pos.x,
        btn_right,
        win_width
    );
}
