use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use crate::steps::app_world::AppWorld;

#[then("all six t-shirt quantity fields shall be blank and aligned on one row")]
fn pf_tshirts_row_blank(app: &AppWorld) {
    let window = app.window();
    let tall = slint::LogicalSize::new(960.0, 960.0);
    window.window().set_size(tall);
    window
        .window()
        .dispatch_event(WindowEvent::Resized { size: tall });
    for val in [
        window.get_person_tshirt_s(),
        window.get_person_tshirt_m(),
        window.get_person_tshirt_l(),
        window.get_person_tshirt_xl(),
        window.get_person_tshirt_xxl(),
        window.get_person_tshirt_xxxl(),
    ] {
        assert_eq!(val.as_str(), "");
    }
    let labels = [
        "T-Shirt S Quantity",
        "T-Shirt M Quantity",
        "T-Shirt L Quantity",
        "T-Shirt XL Quantity",
        "T-Shirt XXL Quantity",
        "T-Shirt XXXL Quantity",
    ];
    let mut first_y = None;
    let mut prev_x = f32::NEG_INFINITY;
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
    for label in labels {
        let el = ElementHandle::find_by_accessible_label(window, label)
            .next()
            .unwrap_or_else(|| panic!("missing '{label}'"));
        let pos = el.absolute_position();
        match first_y {
            None => first_y = Some(pos.y),
            Some(fy) => assert!(
                (pos.y - fy).abs() <= 1.0,
                "expected '{label}' on same row (y={}, fy={fy})",
                pos.y
            ),
        }
        assert!(
            pos.x > prev_x,
            "expected '{label}' to the right of previous"
        );
        prev_x = pos.x;
    }
}
