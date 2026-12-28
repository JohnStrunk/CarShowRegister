use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

const ROW_HEIGHT_PX: f32 = 34.0;

#[then("the People table shall require vertical scrolling")]
fn people_vscroll_needed(app: &AppWorld) {
    let window = app.window();
    let list_el = ElementHandle::find_by_accessible_label(window, "People rows")
        .next()
        .expect("missing 'People rows' list element");
    let visible_height = list_el.size().height;
    let content_height = window.get_people_rows().row_count() as f32 * ROW_HEIGHT_PX;
    assert!(
        content_height > visible_height,
        "expected vertical scrolling (content_height={content_height}, visible_height={visible_height})"
    );
}
