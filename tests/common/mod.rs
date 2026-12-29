use car_show_register::app::AppWindow;
use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;
use slint::platform::{PointerEventButton, WindowEvent};

/// Returns the `(top, bottom)` logical Y bounds of the Person Form Dialog's
/// `ScrollView` viewport, derived from `ui/app.slint` (dialog height
/// `min(640px, root.height - 32px)`, 46px header, 56px footer).
#[allow(dead_code)]
pub fn person_dialog_viewport(window: &AppWindow) -> (f32, f32) {
    let win = window
        .window()
        .size()
        .to_logical(window.window().scale_factor());
    let dialog_h = 640.0_f32.min(win.height - 32.0);
    let dialog_y = (win.height - dialog_h) / 2.0;
    (dialog_y + 46.0, dialog_y + dialog_h - 56.0)
}

/// Dispatches a scroll wheel event at the center of the Person Form Dialog's
/// `ScrollView` viewport. Negative `delta_y` scrolls down; positive scrolls up.
#[allow(dead_code)]
pub fn scroll_person_dialog_by(window: &AppWindow, delta_y: f32) {
    let win = window
        .window()
        .size()
        .to_logical(window.window().scale_factor());
    let (viewport_top, viewport_bottom) = person_dialog_viewport(window);
    let position =
        slint::LogicalPosition::new(win.width / 2.0, (viewport_top + viewport_bottom) / 2.0);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    window
        .window()
        .dispatch_event(WindowEvent::PointerScrolled {
            position,
            delta_x: 0.0,
            delta_y,
        });
}

fn locate_in_person_dialog(
    window: &AppWindow,
    label: &str,
    find: &mut impl FnMut() -> Option<ElementHandle>,
) -> ElementHandle {
    if let Some(found) = find() {
        return found;
    }
    scroll_person_dialog_by(window, 10_000.0);
    if let Some(found) = find() {
        return found;
    }
    for _ in 0..32 {
        scroll_person_dialog_by(window, -160.0);
        if let Some(found) = find() {
            return found;
        }
    }
    panic!("missing element '{label}' in person dialog even after scrolling");
}

fn scroll_step_into_viewport(
    el: &ElementHandle,
    viewport_top: f32,
    viewport_bottom: f32,
) -> Option<f32> {
    let margin = 4.0;
    let el_top = el.absolute_position().y;
    let el_bottom = el_top + el.size().height;
    if el_bottom > viewport_bottom - margin {
        Some(-((el_bottom - viewport_bottom + 24.0).max(60.0)))
    } else if el_top < viewport_top + margin {
        Some((viewport_top - el_top + 24.0).max(60.0))
    } else {
        None
    }
}

/// Finds an accessible element matching `label` and `predicate` inside the
/// Person Form Dialog, scrolling the dialog's `ScrollView` as needed so the
/// element is both mounted and fully within the visible viewport bounds.
#[allow(dead_code)]
pub fn scroll_person_dialog_to_element(
    window: &AppWindow,
    label: &str,
    mut predicate: impl FnMut(&ElementHandle) -> bool,
) -> ElementHandle {
    assert!(
        window.get_person_dialog_visible(),
        "scroll_person_dialog_to_element called for '{label}' while person dialog is hidden"
    );
    let mut find = || ElementHandle::find_by_accessible_label(window, label).find(|h| predicate(h));
    let mut current = locate_in_person_dialog(window, label, &mut find);
    let (viewport_top, viewport_bottom) = person_dialog_viewport(window);

    for _ in 0..16 {
        let Some(delta) = scroll_step_into_viewport(&current, viewport_top, viewport_bottom) else {
            break;
        };
        let prev_top = current.absolute_position().y;
        scroll_person_dialog_by(window, delta);
        let next = find()
            .or_else(|| {
                scroll_person_dialog_by(window, -delta / 2.0);
                find()
            })
            .unwrap_or_else(|| {
                panic!(
                    "element '{label}' disappeared from person dialog after scrolling by {delta}"
                )
            });
        let moved = (next.absolute_position().y - prev_top).abs();
        current = next;
        if moved < 0.5 {
            break;
        }
    }

    current
}

/// Dispatches a left pointer click at the center of `el`.
#[allow(dead_code)]
pub fn click_element_center(window: &AppWindow, el: &ElementHandle) {
    let pos = el.absolute_position();
    let size = el.size();
    let center = slint::LogicalPosition::new(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: center });
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position: center,
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: center,
            button: PointerEventButton::Left,
        });
}
