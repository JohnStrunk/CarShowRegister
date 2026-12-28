use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use crate::steps::app_world::AppWorld;

#[then("the Payment Summary fields shall be ordered Owed, Paid, Due")]
fn pf_amount_order_ok(app: &AppWorld) {
    let window = app.window();
    let tall = slint::LogicalSize::new(960.0, 960.0);
    window.window().set_size(tall);
    window
        .window()
        .dispatch_event(WindowEvent::Resized { size: tall });
    let size = window
        .window()
        .size()
        .to_logical(window.window().scale_factor());
    let center = slint::LogicalPosition::new(size.width / 2.0, size.height / 2.0);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: center });
    window
        .window()
        .dispatch_event(WindowEvent::PointerScrolled {
            position: center,
            delta_x: 0.0,
            delta_y: -600.0,
        });
    let owed = ElementHandle::find_by_accessible_label(window, "Amount Owed")
        .next()
        .expect("missing Amount Owed");
    let due = ElementHandle::find_by_accessible_label(window, "Amount Due")
        .next()
        .expect("missing Amount Due");
    let paid = ElementHandle::find_by_accessible_label(window, "")
        .find(|el| {
            el.accessible_role() == Some(AccessibleRole::TextInput)
                && el
                    .accessible_description()
                    .as_deref()
                    .is_some_and(|d| d.contains("Total amount paid"))
        })
        .expect("missing Amount Paid input");
    assert!(owed.absolute_position().x < paid.absolute_position().x);
    assert!(paid.absolute_position().x < due.absolute_position().x);
}
