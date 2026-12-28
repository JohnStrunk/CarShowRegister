use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Once;

use car_show_register::app::{AppWindow, wire_app};
use car_show_register::dialogs::{FileFilter, SystemDialogs};
use car_show_register::storage::ShowDatabase;
use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;
use slint::platform::{PointerEventButton, WindowEvent};
use tempfile::TempDir;

static INIT: Once = Once::new();

fn init_testing() {
    INIT.call_once(|| {
        i_slint_backend_testing::init_integration_test_with_mock_time();
    });
}

struct StubDialogs {
    open_path: RefCell<Option<PathBuf>>,
    save_path: RefCell<Option<PathBuf>>,
    errors: RefCell<Vec<String>>,
}

impl SystemDialogs for StubDialogs {
    fn open_sqlite_file(&self, _filters: &[FileFilter]) -> Option<PathBuf> {
        self.open_path.borrow_mut().take()
    }

    fn save_sqlite_file(&self, _filters: &[FileFilter]) -> Option<PathBuf> {
        self.save_path.borrow_mut().take()
    }

    fn show_error(&self, message: &str) {
        self.errors.borrow_mut().push(message.to_string());
    }
}

fn pointer_center(window: &AppWindow, label: &str) -> slint::LogicalPosition {
    let handle = ElementHandle::find_by_accessible_label(window, label)
        .next()
        .unwrap_or_else(|| panic!("missing button with accessible label '{label}'"));
    let pos = handle.absolute_position();
    let size = handle.size();
    slint::LogicalPosition::new(pos.x + size.width / 2.0, pos.y + size.height / 2.0)
}

fn pointer_click(window: &AppWindow, label: &str) {
    let position = pointer_center(window, label);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        });
}

fn assert_hover_tooltip(window: &AppWindow, label: &str, expected: &str) {
    assert!(!expected.trim().is_empty(), "empty tooltip for '{label}'");
    let pos = pointer_center(window, label);
    let button_y = ElementHandle::find_by_accessible_label(window, label)
        .next()
        .expect("button handle")
        .absolute_position()
        .y;
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: pos });
    assert!(window.get_tooltip_visible(), "tooltip hidden for '{label}'");
    assert_eq!(window.get_active_tooltip().as_str(), expected);
    let tooltip_el = ElementHandle::find_by_accessible_label(window, "Active tooltip")
        .next()
        .unwrap_or_else(|| panic!("missing floating tooltip element for '{label}'"));
    let dy = (tooltip_el.absolute_position().y - button_y).abs();
    assert!(
        dy <= 80.0,
        "expected floating tooltip near '{label}' (dy={dy}px)"
    );
    window.window().dispatch_event(WindowEvent::PointerMoved {
        position: slint::LogicalPosition::new(0.0, 0.0),
    });
    assert!(
        !window.get_tooltip_visible(),
        "tooltip stayed visible after leaving '{label}'"
    );
    assert!(window.get_active_tooltip().is_empty());
    assert!(
        ElementHandle::find_by_accessible_label(window, "Active tooltip")
            .next()
            .is_none(),
        "floating tooltip element remained mounted after leaving '{label}'"
    );
}

#[test]
fn tooltip_buttons_trigger_hover_and_pointer_click() {
    init_testing();
    let temp = TempDir::new().expect("temp dir");
    let new_db_path = temp.path().join("pointer-click-test");
    let existing_db_path = temp.path().join("existing-open-test.sqlite");
    ShowDatabase::create_new(&existing_db_path)
        .expect("seed existing db")
        .close()
        .expect("close seeded db");

    let window = AppWindow::new().expect("window");
    let exited = Rc::new(Cell::new(false));
    let exited_clone = exited.clone();
    let dialogs = Rc::new(StubDialogs {
        open_path: RefCell::new(None),
        save_path: RefCell::new(Some(new_db_path)),
        errors: RefCell::new(Vec::new()),
    });
    let controller = wire_app(
        &window,
        dialogs.clone(),
        Rc::new(move || exited_clone.set(true)),
    );

    assert_hover_tooltip(&window, "Open...", &window.get_open_button_tooltip());
    assert_hover_tooltip(&window, "New...", &window.get_new_button_tooltip());
    assert_hover_tooltip(&window, "Exit", &window.get_exit_button_tooltip());

    // Clicking "Open..." and cancelling stays on launch view.
    pointer_click(&window, "Open...");
    assert_eq!(window.get_active_view().as_str(), "launch");
    assert!(!controller.has_active_database());

    // Clicking "Open..." with a valid DB opens main view.
    *dialogs.open_path.borrow_mut() = Some(existing_db_path);
    pointer_click(&window, "Open...");
    assert!(
        dialogs.errors.borrow().is_empty(),
        "unexpected error opening valid db: {:?}",
        dialogs.errors.borrow()
    );
    assert_eq!(window.get_active_view().as_str(), "main");
    assert!(controller.has_active_database());

    assert_hover_tooltip(&window, "Configuration", &window.get_config_tab_tooltip());
    assert_hover_tooltip(&window, "Save", &window.get_save_button_tooltip());
    assert_hover_tooltip(&window, "Reset", &window.get_reset_button_tooltip());
    assert_hover_tooltip(
        &window,
        "Close Database",
        &window.get_close_button_tooltip(),
    );

    // T-shirt fields increase left-to-right, then top-to-bottom, and Tab visits them in order.
    let shirt_labels = [
        "T-Shirt Price (S)",
        "T-Shirt Price (M)",
        "T-Shirt Price (L)",
        "T-Shirt Price (XL)",
        "T-Shirt Price (XXL)",
        "T-Shirt Price (XXXL)",
    ];
    let shirt_handles: Vec<ElementHandle> = shirt_labels
        .iter()
        .map(|label| {
            ElementHandle::find_by_accessible_label(&window, label)
                .find(|h| {
                    h.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::TextInput)
                })
                .unwrap_or_else(|| panic!("missing text-input field '{label}'"))
        })
        .collect();
    let pos: Vec<_> = shirt_handles
        .iter()
        .map(|h| h.absolute_position())
        .collect();
    // Row 1: S left of M; Row 2: L left of XL; Row 3: XXL left of XXXL.
    assert!(pos[0].x < pos[1].x, "expected S left of M");
    assert!(
        (pos[0].y - pos[1].y).abs() < 2.0,
        "expected S and M on same row"
    );
    assert!(pos[2].x < pos[3].x, "expected L left of XL");
    assert!(
        (pos[2].y - pos[3].y).abs() < 2.0,
        "expected L and XL on same row"
    );
    assert!(pos[4].x < pos[5].x, "expected XXL left of XXXL");
    assert!(
        (pos[4].y - pos[5].y).abs() < 2.0,
        "expected XXL and XXXL on same row"
    );
    assert!(
        pos[0].y < pos[2].y && pos[2].y < pos[4].y,
        "expected rows top-to-bottom"
    );

    // Verify Tab order traverses S -> M -> L -> XL -> XXL -> XXXL by typing into each field.
    window.set_config_tshirt_s("".into());
    window.set_config_tshirt_m("".into());
    window.set_config_tshirt_l("".into());
    window.set_config_tshirt_xl("".into());
    window.set_config_tshirt_xxl("".into());
    window.set_config_tshirt_xxxl("".into());
    let s_pos = shirt_handles[0].absolute_position();
    let s_size = shirt_handles[0].size();
    let s_center =
        slint::LogicalPosition::new(s_pos.x + s_size.width / 2.0, s_pos.y + s_size.height / 2.0);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: s_center });
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position: s_center,
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: s_center,
            button: PointerEventButton::Left,
        });
    let tab_values = ["11", "12", "13", "14", "15", "16"];
    let tab: slint::SharedString = slint::platform::Key::Tab.into();
    for (i, val) in tab_values.iter().enumerate() {
        for ch in val.chars() {
            let text: slint::SharedString = ch.to_string().into();
            window
                .window()
                .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            window
                .window()
                .dispatch_event(WindowEvent::KeyReleased { text });
        }
        if i + 1 < tab_values.len() {
            window
                .window()
                .dispatch_event(WindowEvent::KeyPressed { text: tab.clone() });
            window
                .window()
                .dispatch_event(WindowEvent::KeyReleased { text: tab.clone() });
        }
    }
    let actual = [
        window.get_config_tshirt_s().to_string(),
        window.get_config_tshirt_m().to_string(),
        window.get_config_tshirt_l().to_string(),
        window.get_config_tshirt_xl().to_string(),
        window.get_config_tshirt_xxl().to_string(),
        window.get_config_tshirt_xxxl().to_string(),
    ];
    assert_eq!(
        actual,
        [
            "11.00".to_string(),
            "12.00".to_string(),
            "13.00".to_string(),
            "14.00".to_string(),
            "15.00".to_string(),
            "16".to_string(),
        ]
    );
    // Reset back to clean database values for subsequent assertions.
    window.invoke_config_reset_clicked();
    assert!(!window.get_has_unsaved_changes());

    // Disabled Save/Reset buttons report disabled accessibility state and ignore clicks.
    assert!(!window.get_has_unsaved_changes());
    let save_btn = ElementHandle::find_by_accessible_label(&window, "Save")
        .next()
        .expect("Save button");
    let reset_btn = ElementHandle::find_by_accessible_label(&window, "Reset")
        .next()
        .expect("Reset button");
    assert_eq!(save_btn.accessible_enabled(), Some(false));
    assert_eq!(reset_btn.accessible_enabled(), Some(false));
    pointer_click(&window, "Save");
    assert!(!window.get_error_modal_visible());

    // Editing to invalid enables Save/Reset; clicking Save shows error modal dismissed via Escape/OK.
    window.invoke_config_field_edited(0, "bad".into());
    assert!(window.get_has_unsaved_changes());
    assert_eq!(save_btn.accessible_enabled(), Some(true));
    assert_eq!(reset_btn.accessible_enabled(), Some(true));
    pointer_click(&window, "Save");
    assert!(window.get_error_modal_visible());
    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: slint::platform::Key::Escape.into(),
    });
    assert!(!window.get_error_modal_visible());

    pointer_click(&window, "Save");
    assert!(window.get_error_modal_visible());
    pointer_click(&window, "OK");
    assert!(!window.get_error_modal_visible());

    // Clicking Reset restores stored value and disables Save/Reset.
    pointer_click(&window, "Reset");
    assert!(!window.get_has_unsaved_changes());
    assert_eq!(window.get_config_member_fee().as_str(), "0.00");

    // Edit to dirty, trigger unsaved modal via Close Database, test Escape, Cancel, and Discard.
    window.invoke_config_field_edited(0, "25.00".into());
    assert!(window.get_has_unsaved_changes());
    pointer_click(&window, "Close Database");
    assert!(window.get_unsaved_modal_visible());
    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: slint::platform::Key::Escape.into(),
    });
    assert!(!window.get_unsaved_modal_visible());
    assert_eq!(window.get_active_view().as_str(), "main");

    pointer_click(&window, "Close Database");
    assert!(window.get_unsaved_modal_visible());
    pointer_click(&window, "Cancel");
    assert!(!window.get_unsaved_modal_visible());
    assert_eq!(window.get_active_view().as_str(), "main");
    assert_eq!(window.get_config_member_fee().as_str(), "25.00");

    pointer_click(&window, "Close Database");
    assert!(window.get_unsaved_modal_visible());
    pointer_click(&window, "Discard");
    assert_eq!(window.get_active_view().as_str(), "launch");
    assert!(!controller.has_active_database());

    // Clicking "New..." via pointer creates the database and enters main view.
    pointer_click(&window, "New...");
    assert_eq!(window.get_active_view().as_str(), "main");
    assert!(controller.has_active_database());

    pointer_click(&window, "Close Database");
    assert_eq!(window.get_active_view().as_str(), "launch");
    assert!(!controller.has_active_database());

    // Clicking "Exit" via pointer invokes the exit callback.
    pointer_click(&window, "Exit");
    assert!(exited.get());
}
