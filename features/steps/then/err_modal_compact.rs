use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;
use slint::ComponentHandle;

use crate::steps::app_world::AppWorld;

#[then("the error modal shall fit within the window without requiring vertical scrolling")]
fn err_modal_compact(app: &AppWorld) {
    let window = app.window();
    let win_size = window.window().size();
    let scale = window.window().scale_factor();
    let win_w = win_size.width as f32 / scale;
    let win_h = win_size.height as f32 / scale;

    let dialog = ElementHandle::find_by_accessible_label(window, "Error dialog")
        .next()
        .expect("missing 'Error dialog' element");
    let scroll = ElementHandle::find_by_accessible_label(window, "Error message scroll area")
        .next()
        .expect("missing 'Error message scroll area' element");
    let msg = ElementHandle::find_by_accessible_label(window, "Error message text")
        .next()
        .expect("missing 'Error message text' element");
    let ok = ElementHandle::find_by_accessible_label(window, "OK")
        .next()
        .expect("missing 'OK' button");

    let d_pos = dialog.absolute_position();
    let d_size = dialog.size();
    assert!(
        d_pos.x >= 0.0
            && d_pos.y >= 0.0
            && d_pos.x + d_size.width <= win_w + 0.5
            && d_pos.y + d_size.height <= win_h + 0.5,
        "modal extends beyond window ({win_w}x{win_h}): pos={d_pos:?}, size={d_size:?}"
    );
    assert!(
        d_size.height < win_h * 0.6,
        "expected compact short-message modal height (< {}), got {}",
        win_h * 0.6,
        d_size.height
    );
    assert!(
        msg.size().height <= scroll.size().height + 0.5,
        "short message should not require scrolling (msg={}, scroll={})",
        msg.size().height,
        scroll.size().height
    );
    let ok_pos = ok.absolute_position();
    let ok_size = ok.size();
    assert!(
        ok_pos.y >= 0.0 && ok_pos.y + ok_size.height <= win_h + 0.5,
        "OK button not visible in window ({win_h}): pos={ok_pos:?}, size={ok_size:?}"
    );
}
