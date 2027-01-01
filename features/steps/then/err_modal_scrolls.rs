use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;
use slint::ComponentHandle;

use crate::steps::app_world::AppWorld;

#[then(
    "the error modal shall fit within the window with visible controls and a scrollable message area"
)]
fn err_modal_scrolls(app: &AppWorld) {
    let window = app.window();
    let win_size = window.window().size();
    let scale = window.window().scale_factor();
    let win_w = win_size.width as f32 / scale;
    let win_h = win_size.height as f32 / scale;

    let dialog = ElementHandle::find_by_accessible_label(window, "Error dialog")
        .next()
        .expect("missing 'Error dialog' element");
    let title = ElementHandle::find_by_accessible_label(window, "Error dialog title")
        .next()
        .expect("missing 'Error dialog title' element");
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
        d_pos.x >= 0.0 && d_pos.y >= 0.0,
        "modal top-left off screen: {d_pos:?}"
    );
    assert!(
        d_pos.x + d_size.width <= win_w + 0.5 && d_pos.y + d_size.height <= win_h + 0.5,
        "modal extends beyond window ({win_w}x{win_h}): pos={d_pos:?}, size={d_size:?}"
    );

    let t_pos = title.absolute_position();
    let t_size = title.size();
    assert!(
        t_pos.y >= 0.0 && t_pos.y + t_size.height <= win_h + 0.5,
        "title not visible in window ({win_h}): pos={t_pos:?}, size={t_size:?}"
    );

    let ok_pos = ok.absolute_position();
    let ok_size = ok.size();
    assert!(
        ok_pos.y >= 0.0 && ok_pos.y + ok_size.height <= win_h + 0.5,
        "OK button not visible in window ({win_h}): pos={ok_pos:?}, size={ok_size:?}"
    );
    assert!(
        ok_pos.y >= t_pos.y + t_size.height,
        "expected OK button below title"
    );

    assert!(
        msg.size().height > scroll.size().height,
        "expected message text ({}) to exceed scroll area height ({}) so scrolling is active",
        msg.size().height,
        scroll.size().height
    );
}
