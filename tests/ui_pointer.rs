use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Once;

use car_show_register::app::{AppWindow, wire_app};
use car_show_register::dialogs::{FileFilter, SystemDialogs};
use i_slint_backend_testing::ElementHandle;
use rusqlite::Connection;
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
    {
        let conn = Connection::open(&existing_db_path).expect("seed existing db");
        conn.execute_batch("PRAGMA journal_mode = DELETE; PRAGMA user_version = 1;")
            .expect("seed pragmas");
    }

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

    assert_hover_tooltip(
        &window,
        "Close Database",
        &window.get_close_button_tooltip(),
    );

    pointer_click(&window, "Close Database");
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
