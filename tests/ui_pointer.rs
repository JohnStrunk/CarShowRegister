mod common;

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Once;

use car_show_register::app::{AppWindow, wire_app};
use car_show_register::dialogs::{FileFilter, SystemDialogs};
use car_show_register::people_table::PeopleSortColumn;
use car_show_register::registration::{
    InitialItems, PersonInput, ShowPrices, TShirtOrderInput, TShirtSize, VehicleInput,
    VendorBoothInput, create_person, set_fees_paid, update_show_prices,
};
use car_show_register::storage::ShowDatabase;
use car_show_register::view_tables::{
    OwnersSortColumn, TShirtsSortColumn, VehiclesSortColumn, VendorsSortColumn,
};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, Model};
use tempfile::TempDir;

static INIT: Once = Once::new();

fn init_testing() {
    INIT.call_once(|| {
        i_slint_backend_testing::init_integration_test_with_mock_time();
    });
}

fn create_window() -> AppWindow {
    let window = AppWindow::new().expect("window");
    let initial_size = slint::LogicalSize::new(900.0, 640.0);
    window.window().set_size(initial_size);
    window
        .window()
        .dispatch_event(WindowEvent::Resized { size: initial_size });
    window
}

struct StubDialogs {
    open_path: RefCell<Option<PathBuf>>,
    save_path: RefCell<Option<PathBuf>>,
    errors: RefCell<Vec<String>>,
    opened_urls: RefCell<Vec<String>>,
    next_open_url_result: RefCell<Result<(), String>>,
}

impl Default for StubDialogs {
    fn default() -> Self {
        Self {
            open_path: RefCell::new(None),
            save_path: RefCell::new(None),
            errors: RefCell::new(Vec::new()),
            opened_urls: RefCell::new(Vec::new()),
            next_open_url_result: RefCell::new(Ok(())),
        }
    }
}

impl SystemDialogs for StubDialogs {
    fn open_sqlite_file(&self, _filters: &[FileFilter]) -> Option<PathBuf> {
        self.open_path.borrow_mut().take()
    }

    fn save_sqlite_file(&self, _filters: &[FileFilter]) -> Option<PathBuf> {
        self.save_path.borrow_mut().take()
    }

    fn open_csv_file(&self, _filters: &[FileFilter]) -> Option<PathBuf> {
        None
    }

    fn save_csv_file(&self, _filters: &[FileFilter], _default_file_name: &str) -> Option<PathBuf> {
        None
    }

    fn show_error(&self, message: &str) {
        self.errors.borrow_mut().push(message.to_string());
    }

    fn print_report(
        &self,
        _report: &car_show_register::reports::PaginatedReport,
    ) -> Result<car_show_register::print_backend::PrintOutcome, String> {
        Ok(car_show_register::print_backend::PrintOutcome::Printed)
    }

    fn print_cards(
        &self,
        _deck: &car_show_register::cards::WindshieldCardDeck,
    ) -> Result<car_show_register::print_backend::PrintOutcome, String> {
        Ok(car_show_register::print_backend::PrintOutcome::Printed)
    }

    fn open_url(&self, url: &str) -> Result<(), String> {
        self.opened_urls.borrow_mut().push(url.to_string());
        self.next_open_url_result.borrow().clone()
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

fn assert_role_hover_tooltip(
    window: &AppWindow,
    label: &str,
    expected: &str,
    role: AccessibleRole,
) {
    assert!(!expected.trim().is_empty(), "empty tooltip for '{label}'");
    let handle = ElementHandle::find_by_accessible_label(window, label)
        .find(|h| h.accessible_role() == Some(role))
        .unwrap_or_else(|| panic!("missing {role:?} element with accessible label '{label}'"));
    let pos = handle.absolute_position();
    let size = handle.size();
    let center = slint::LogicalPosition::new(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
    let button_y = pos.y;
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: center });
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
    run_launch_and_config_pointer_checks();
    run_people_tab_pointer_checks();
    run_ui_polish_checks();
}

fn run_launch_and_config_pointer_checks() {
    let temp = TempDir::new().expect("temp dir");
    let new_db_path = temp.path().join("pointer-click-test");
    let existing_db_path = temp.path().join("existing-open-test.sqlite");
    ShowDatabase::create_new(&existing_db_path)
        .expect("seed existing db")
        .close()
        .expect("close seeded db");

    let window = create_window();
    let exited = Rc::new(Cell::new(false));
    let exited_clone = exited.clone();
    let dialogs = Rc::new(StubDialogs {
        open_path: RefCell::new(None),
        save_path: RefCell::new(Some(new_db_path)),
        errors: RefCell::new(Vec::new()),
        ..StubDialogs::default()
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

    // Clicking in the empty left area of a right-aligned PriceField focuses it.
    let member_fee_input = ElementHandle::find_by_accessible_label(&window, "Member Vehicle Fee")
        .find(|h| h.accessible_role() == Some(AccessibleRole::TextInput))
        .expect("Member Vehicle Fee input");
    let left_click = slint::LogicalPosition::new(
        member_fee_input.absolute_position().x - 40.0,
        member_fee_input.absolute_position().y + member_fee_input.size().height / 2.0,
    );
    window.set_config_member_fee("".into());
    window.window().dispatch_event(WindowEvent::PointerMoved {
        position: left_click,
    });
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position: left_click,
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: left_click,
            button: PointerEventButton::Left,
        });
    dispatch_key_text(&window, "42");
    assert_eq!(
        window.get_config_member_fee().as_str(),
        "42",
        "clicking left empty space inside right-aligned PriceField should focus it"
    );
    window.invoke_config_reset_clicked();

    // Shirt fields increase left-to-right, then top-to-bottom, and Tab visits them in order.
    let shirt_labels = [
        "Shirt Price (S)",
        "Shirt Price (M)",
        "Shirt Price (L)",
        "Shirt Price (XL)",
        "Shirt Price (XXL)",
        "Shirt Price (XXXL)",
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
            "11".to_string(),
            "12".to_string(),
            "13".to_string(),
            "14".to_string(),
            "15".to_string(),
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
    assert_eq!(window.get_config_member_fee().as_str(), "0");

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

fn run_people_tab_pointer_checks() {
    let temp = TempDir::new().expect("temp dir");
    let empty_db_path = temp.path().join("empty-people.sqlite");
    ShowDatabase::create_new(&empty_db_path)
        .expect("seed empty db")
        .close()
        .expect("close empty db");

    let seeded_db_path = temp.path().join("seeded-people.sqlite");
    let mut db = ShowDatabase::create_new(&seeded_db_path).expect("seed people db");
    let prices = ShowPrices {
        member_vehicle_fee_cents: 1500,
        non_member_vehicle_fee_cents: 2500,
        booth_space_fee_cents: 5000,
        ..ShowPrices::default()
    };
    update_show_prices(&mut db, &prices).expect("set prices");
    let person = |first: &str, last: &str, member: bool| PersonInput {
        first_name: first.to_string(),
        last_name: last.to_string(),
        street_address: "1 Main St".to_string(),
        city: "Town".to_string(),
        state: "IL".to_string(),
        zip: "60000".to_string(),
        phone: Some("5551234567".to_string()),
        email: Some(format!("{first}@example.com")),
        is_club_member: member,
    };
    let p1 = create_person(
        &mut db,
        &person("Alice", "smith", true),
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1965,
                make: "Ford".to_string(),
                model: "Mustang".to_string(),
                is_featured: false,
            }],
            ..InitialItems::default()
        },
    )
    .expect("p1");
    set_fees_paid(&mut db, p1.person.id, 3000).expect("overpay p1");
    let p2 = create_person(
        &mut db,
        &person("Zack", "Zebra", false),
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1970,
                make: "Chevy".to_string(),
                model: "Camaro".to_string(),
                is_featured: false,
            }],
            ..InitialItems::default()
        },
    )
    .expect("p2");
    set_fees_paid(&mut db, p2.person.id, 1000).expect("partial pay p2");
    db.close().expect("close seeded db");

    let window = create_window();
    let dialogs = Rc::new(StubDialogs {
        open_path: RefCell::new(Some(empty_db_path)),
        save_path: RefCell::new(None),
        errors: RefCell::new(Vec::new()),
        ..StubDialogs::default()
    });
    let _controller = wire_app(&window, dialogs.clone(), Rc::new(|| {}));

    // Open empty DB, hover People tab, click into People tab.
    pointer_click(&window, "Open...");
    assert_eq!(window.get_active_tab_index(), 0);
    assert_hover_tooltip(&window, "People", &window.get_people_tab_tooltip());
    pointer_click(&window, "People");
    assert_eq!(window.get_active_tab_index(), 1);
    assert_eq!(window.get_active_tab_label().as_str(), "People");

    // Empty state message is displayed.
    assert!(
        ElementHandle::find_by_accessible_label(&window, "No people registered.")
            .next()
            .is_some(),
        "expected empty-state message"
    );

    // Add Person... is enabled, positioned top-right above table, shows tooltip, and opens Add dialog.
    assert_hover_tooltip(
        &window,
        "Add Person...",
        &window.get_add_person_button_tooltip(),
    );
    let add_btn = ElementHandle::find_by_accessible_label(&window, "Add Person...")
        .next()
        .expect("Add Person... button");
    assert_eq!(add_btn.accessible_enabled(), Some(true));
    let name_header = ElementHandle::find_by_accessible_label(&window, "Name")
        .next()
        .expect("Name header");
    let due_header = ElementHandle::find_by_accessible_label(&window, "Due")
        .next()
        .expect("Due header");
    assert!(
        add_btn.absolute_position().y + add_btn.size().height
            <= name_header.absolute_position().y + 1.0
    );
    assert!(
        add_btn.absolute_position().x + add_btn.size().width >= due_header.absolute_position().x
    );
    pointer_click(&window, "Add Person...");
    assert!(window.get_person_dialog_visible());
    assert_eq!(window.get_person_dialog_title().as_str(), "Add Person");
    assert_eq!(
        window.get_person_state_index(),
        car_show_register::person_form::DEFAULT_STATE_INDEX as i32
    );
    assert_eq!(window.get_person_owed_text().as_str(), "$0");
    assert_eq!(window.get_person_due_text().as_str(), "$0");
    assert!(!window.get_person_dialog_dirty());
    let dlg_save = ElementHandle::find_by_accessible_label(&window, "Save")
        .next()
        .expect("dialog Save button");
    let dlg_reset = ElementHandle::find_by_accessible_label(&window, "Reset")
        .next()
        .expect("dialog Reset button");
    assert_eq!(dlg_save.accessible_enabled(), Some(false));
    assert_eq!(dlg_reset.accessible_enabled(), Some(false));
    pointer_click(&window, "Cancel");
    assert!(!window.get_person_dialog_visible());
    assert_eq!(window.get_active_tab_index(), 1);

    // All 8 column headers expose tooltips.
    for col in PeopleSortColumn::ALL {
        assert_role_hover_tooltip(&window, col.label(), col.tooltip(), AccessibleRole::Button);
    }

    // Close and open seeded database.
    pointer_click(&window, "Configuration");
    pointer_click(&window, "Close Database");
    *dialogs.open_path.borrow_mut() = Some(seeded_db_path.clone());
    pointer_click(&window, "Open...");
    pointer_click(&window, "People");

    let row_ids = |w: &AppWindow| -> Vec<String> {
        let model = w.get_people_rows();
        (0..model.row_count())
            .map(|i| model.row_data(i).expect("row").id.to_string())
            .collect()
    };

    // Default sort: case-insensitive Name ascending ('smith' < 'Zebra').
    assert_eq!(window.get_people_sort_column(), 0);
    assert!(window.get_people_sort_ascending());
    assert_eq!(row_ids(&window), vec!["1", "2"]);

    // Click Name header via pointer -> descending.
    pointer_click(&window, "Name");
    assert_eq!(window.get_people_sort_column(), 0);
    assert!(!window.get_people_sort_ascending());
    assert_eq!(row_ids(&window), vec!["2", "1"]);

    // Click Member header -> club members first (id 1 then id 2).
    pointer_click(&window, "Member");
    assert_eq!(window.get_people_sort_column(), 1);
    assert!(window.get_people_sort_ascending());
    assert_eq!(row_ids(&window), vec!["1", "2"]);

    // Click Due header -> overpaid ($15.00 credit) before $15.00 due.
    pointer_click(&window, "Due");
    assert_eq!(window.get_people_sort_column(), 7);
    assert!(window.get_people_sort_ascending());
    assert_eq!(row_ids(&window), vec!["1", "2"]);
    let r0 = window.get_people_rows().row_data(0).expect("row 0");
    assert_eq!(r0.due.as_str(), "($15)");
    assert!(r0.due_overpaid);

    // Switch away, update Member Vehicle Fee, save, and return -> refreshed fees with sort retained.
    pointer_click(&window, "Configuration");
    window.invoke_config_field_edited(0, "20.00".into());
    pointer_click(&window, "Save");
    pointer_click(&window, "People");
    assert_eq!(window.get_people_sort_column(), 7);
    assert!(window.get_people_sort_ascending());
    let r0 = window.get_people_rows().row_data(0).expect("row 0");
    assert_eq!(r0.owed.as_str(), "$20");
    assert_eq!(r0.due.as_str(), "($10)");
    assert!(r0.due_overpaid);

    // Click row 0 via pointer to open Edit Person dialog with overpaid formatting.
    pointer_click(&window, "People row 0");
    assert!(window.get_person_dialog_visible());
    assert_eq!(window.get_person_dialog_title().as_str(), "Edit Person");
    assert_eq!(window.get_person_first_name().as_str(), "Alice");
    assert_eq!(window.get_person_last_name().as_str(), "smith");
    assert_eq!(window.get_person_phone().as_str(), "555-123-4567");
    assert_eq!(window.get_person_owed_text().as_str(), "$20");
    assert_eq!(window.get_person_due_text().as_str(), "($10)");
    assert!(window.get_person_due_overpaid());
    pointer_click(&window, "Cancel");
    assert!(!window.get_person_dialog_visible());

    // Close and reopen -> sort resets to Name ascending.
    pointer_click(&window, "Configuration");
    pointer_click(&window, "Close Database");
    *dialogs.open_path.borrow_mut() = Some(seeded_db_path);
    pointer_click(&window, "Open...");
    pointer_click(&window, "People");
    assert_eq!(window.get_people_sort_column(), 0);
    assert!(window.get_people_sort_ascending());
    assert_eq!(row_ids(&window), vec!["1", "2"]);

    // Resizing keeps all 8 column headers and People rows inside the window width.
    let resized = slint::LogicalSize::new(1200.0, 720.0);
    window.window().set_size(resized);
    window
        .window()
        .dispatch_event(WindowEvent::Resized { size: resized });
    let mut prev_right = f32::NEG_INFINITY;
    for col in PeopleSortColumn::ALL {
        let el = ElementHandle::find_by_accessible_label(&window, col.label())
            .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
            .unwrap_or_else(|| panic!("missing header '{}'", col.label()));
        let pos = el.absolute_position();
        let right = pos.x + el.size().width;
        assert!(pos.x >= prev_right - 0.5);
        assert!(right <= resized.width + 0.5);
        prev_right = right;
    }
    let list_el = ElementHandle::find_by_accessible_label(&window, "People rows")
        .next()
        .expect("missing 'People rows' list element");
    assert!(list_el.absolute_position().x + list_el.size().width <= resized.width + 0.5);

    drop(window);
    pointer_view_tabs_tooltips_row_edit_and_live_refresh();
}

fn pointer_view_tabs_tooltips_row_edit_and_live_refresh() {
    init_testing();
    let temp = TempDir::new().expect("temp dir");
    let db_path = temp.path().join("views-pointer.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("create db");

    create_person(
        &mut db,
        &PersonInput {
            first_name: "Alice".to_string(),
            last_name: "Adams".to_string(),
            street_address: "1 Main St".to_string(),
            city: "Town".to_string(),
            state: "IL".to_string(),
            zip: "60000".to_string(),
            phone: Some("5551112222".to_string()),
            email: None,
            is_club_member: true,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1965,
                make: "Ford".to_string(),
                model: "Mustang".to_string(),
                is_featured: true,
            }],
            vendor_booths: vec![
                VendorBoothInput {
                    quantity: 2,
                    company_name: Some("Alice Co".to_string()),
                    description: "Parts".to_string(),
                },
                VendorBoothInput {
                    quantity: 1,
                    company_name: None,
                    description: "Decals".to_string(),
                },
            ],
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::L,
                quantity: 3,
            }],
        },
    )
    .expect("create person");
    db.close().expect("close db");

    let window = create_window();
    let dialogs = Rc::new(StubDialogs {
        open_path: RefCell::new(Some(db_path)),
        save_path: RefCell::new(None),
        errors: RefCell::new(Vec::new()),
        ..StubDialogs::default()
    });
    let exit_called = Rc::new(Cell::new(false));
    let exit_flag = exit_called.clone();
    let _controller = wire_app(
        &window,
        dialogs,
        Rc::new(move || {
            exit_flag.set(true);
        }),
    );

    pointer_click(&window, "Open...");

    // Tab hover tooltips for all four new tabs.
    assert_role_hover_tooltip(
        &window,
        "Owners",
        "View people with registered vehicles, contact details, and car numbers.",
        AccessibleRole::Tab,
    );
    assert_role_hover_tooltip(
        &window,
        "Vehicles",
        "View all registered vehicles, featured status, and owner details.",
        AccessibleRole::Tab,
    );
    assert_role_hover_tooltip(
        &window,
        "Vendors",
        "View all vendor booth records, spaces, and descriptions.",
        AccessibleRole::Tab,
    );
    assert_role_hover_tooltip(
        &window,
        "Shirts",
        "View shirt orders by person and size.",
        AccessibleRole::Tab,
    );
    assert_eq!(
        ElementHandle::find_by_accessible_label(&window, "Reports").count(),
        0,
        "Reports tab must be removed"
    );

    // Owners tab: no Add Person button, column tooltips, row click opens Edit Person.
    pointer_click(&window, "Owners");
    assert_eq!(window.get_active_tab_index(), 2);
    assert_eq!(
        ElementHandle::find_by_accessible_label(&window, "Add Person...").count(),
        0
    );
    for col in OwnersSortColumn::ALL {
        assert_role_hover_tooltip(&window, col.label(), col.tooltip(), AccessibleRole::Button);
    }
    pointer_click(&window, "Owners row 0");
    assert!(window.get_person_dialog_visible());
    assert_eq!(window.get_person_last_name().as_str(), "Adams");
    pointer_click(&window, "Cancel");

    // Vehicles tab: tooltips, Featured checkbox label, row click & live refresh on save.
    pointer_click(&window, "Vehicles");
    assert_eq!(window.get_active_tab_index(), 3);
    assert_eq!(
        ElementHandle::find_by_accessible_label(&window, "Add Person...").count(),
        0
    );
    for col in VehiclesSortColumn::ALL {
        assert_role_hover_tooltip(&window, col.label(), col.tooltip(), AccessibleRole::Button);
    }
    assert_eq!(
        ElementHandle::find_by_accessible_label(&window, "Featured")
            .filter(|h| h.accessible_role() == Some(AccessibleRole::Checkbox))
            .count(),
        1
    );
    pointer_click(&window, "Vehicles row 0");
    assert!(window.get_person_dialog_visible());
    window.invoke_person_vehicle_featured_toggled(0, false);
    pointer_click(&window, "Save");
    assert!(!window.get_person_dialog_visible());
    assert_eq!(window.get_active_tab_index(), 3);
    let updated_car = window
        .get_vehicles_rows()
        .row_data(0)
        .expect("vehicle row 0");
    assert!(!updated_car.is_featured);

    // Vendors tab: repeated rows per booth, tooltips, row click.
    pointer_click(&window, "Vendors");
    assert_eq!(window.get_active_tab_index(), 4);
    assert_eq!(window.get_vendors_rows().row_count(), 2);
    assert_eq!(
        ElementHandle::find_by_accessible_label(&window, "Add Person...").count(),
        0
    );
    for col in VendorsSortColumn::ALL {
        assert_role_hover_tooltip(&window, col.label(), col.tooltip(), AccessibleRole::Button);
    }
    pointer_click(&window, "Vendors row 1");
    assert!(window.get_person_dialog_visible());
    pointer_click(&window, "Cancel");

    // Shirts tab: tooltips, zero quantities shown as "-", row click.
    pointer_click(&window, "Shirts");
    assert_eq!(window.get_active_tab_index(), 5);
    assert_eq!(
        ElementHandle::find_by_accessible_label(&window, "Add Person...").count(),
        0
    );
    for col in TShirtsSortColumn::ALL {
        assert_role_hover_tooltip(&window, col.label(), col.tooltip(), AccessibleRole::Button);
    }
    let shirt_row = window.get_tshirts_rows().row_data(0).expect("tshirt row 0");
    assert_eq!(shirt_row.s.as_str(), "-");
    assert_eq!(shirt_row.l.as_str(), "3");
    pointer_click(&window, "Shirts row 0");
    assert!(window.get_person_dialog_visible());
    pointer_click(&window, "Cancel");
}

fn dispatch_key_text(window: &AppWindow, text: &str) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.into() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: text.into() });
}

fn scroll_dialog_by(window: &AppWindow, delta_y: f32) {
    common::scroll_person_dialog_by(window, delta_y);
}

fn find_scrolling(window: &AppWindow, label: &str) -> ElementHandle {
    common::scroll_person_dialog_to_element(window, label, |_| true)
}

fn pointer_click_scrolling(window: &AppWindow, label: &str) {
    let handle = find_scrolling(window, label);
    common::click_element_center(window, &handle);
}

fn run_ui_polish_checks() {
    let temp = TempDir::new().expect("temp dir");
    let db_path = temp.path().join("polish-test.sqlite");
    ShowDatabase::create_new(&db_path)
        .expect("create db")
        .close()
        .expect("close db");

    let window = create_window();
    let dialogs = Rc::new(StubDialogs {
        open_path: RefCell::new(Some(db_path)),
        save_path: RefCell::new(None),
        errors: RefCell::new(Vec::new()),
        ..StubDialogs::default()
    });
    let _controller = wire_app(&window, dialogs, Rc::new(|| {}));

    pointer_click(&window, "Open...");
    assert_eq!(window.get_active_view().as_str(), "main");

    // Configuration Show Name auto-capitalizes on blur.
    let show_name = ElementHandle::find_by_accessible_label(&window, "Show Name")
        .next()
        .expect("Show Name input");
    show_name.invoke_accessible_default_action();
    window.invoke_config_show_name_edited("autumn classic car show".into());
    window.invoke_config_show_name_blur();
    assert_eq!(
        window.get_config_show_name().as_str(),
        "Autumn Classic Car Show"
    );
    pointer_click(&window, "Save");

    // Open People -> Add Person -> First Name should receive focus immediately.
    pointer_click(&window, "People");
    pointer_click(&window, "Add Person...");
    assert!(window.get_person_dialog_visible());
    let first_name_el = ElementHandle::find_by_accessible_label(&window, "First Name")
        .next()
        .expect("First Name input");

    // Long text typed immediately goes to First Name (proving focus) and scrolls horizontally.
    let before_x = first_name_el.absolute_position().x;
    let long_text = "a".repeat(80);
    dispatch_key_text(&window, &long_text);
    assert_eq!(
        window.get_person_first_name().as_str(),
        long_text.as_str(),
        "First Name input should be focused when Person dialog opens"
    );
    let after_el = ElementHandle::find_by_accessible_label(&window, "First Name")
        .next()
        .expect("First Name input after typing");
    assert!(
        after_el.absolute_position().x < before_x,
        "expected long input to scroll left (before_x={before_x}, after_x={})",
        after_el.absolute_position().x
    );

    // Escape still closes the dialog when First Name is focused.
    dispatch_key_text(&window, "\u{1b}");
    assert!(!window.get_person_dialog_visible());

    // Re-open Add Person with tall viewport for layout, state jump, t-shirt, and add-item focus tests.
    let tall = slint::LogicalSize::new(960.0, 960.0);
    window.window().set_size(tall);
    window
        .window()
        .dispatch_event(WindowEvent::Resized { size: tall });
    pointer_click(&window, "Add Person...");
    assert!(window.get_person_dialog_visible());

    // All 6 t-shirt fields sit on one horizontal line and start blank.
    scroll_dialog_by(&window, -600.0);
    let tshirt_labels = [
        "Shirt S Quantity",
        "Shirt M Quantity",
        "Shirt L Quantity",
        "Shirt XL Quantity",
        "Shirt XXL Quantity",
        "Shirt XXXL Quantity",
    ];
    let mut tshirt_ys = Vec::new();
    let mut prev_tshirt_x = f32::NEG_INFINITY;
    for label in tshirt_labels {
        let el = find_scrolling(&window, label);
        let pos = el.absolute_position();
        tshirt_ys.push(pos.y);
        assert!(
            pos.x > prev_tshirt_x,
            "expected '{label}' to the right of previous size"
        );
        prev_tshirt_x = pos.x;
    }
    let first_y = tshirt_ys[0];
    for (idx, y) in tshirt_ys.iter().enumerate() {
        assert!(
            (y - first_y).abs() <= 1.0,
            "expected t-shirt input {idx} on same row (y={y}, first_y={first_y})"
        );
    }
    assert_eq!(window.get_person_tshirt_s().as_str(), "");
    window.invoke_person_tshirt_edited(0, "0".into());
    window.invoke_person_tshirt_blur(0);
    assert_eq!(window.get_person_tshirt_s().as_str(), "");

    // Payment Summary order: Amount Owed, Amount Paid, Amount Due.
    let owed_el = find_scrolling(&window, "Amount Owed");
    let due_el = find_scrolling(&window, "Amount Due");
    // PriceField for Amount Paid has tooltip text accessible-description and empty label.
    let paid_el = ElementHandle::find_by_accessible_label(&window, "")
        .find(|el| {
            el.accessible_role() == Some(AccessibleRole::TextInput)
                && el
                    .accessible_description()
                    .as_deref()
                    .is_some_and(|d| d.contains("Total amount paid"))
        })
        .expect("Amount Paid input");
    assert!(owed_el.absolute_position().x < paid_el.absolute_position().x);
    assert!(paid_el.absolute_position().x < due_el.absolute_position().x);

    // State dropdown first-letter jump via key press when focused.
    scroll_dialog_by(&window, 800.0);
    let state_el = ElementHandle::find_by_accessible_label(&window, "State")
        .next()
        .expect("State dropdown");
    let state_pos = state_el.absolute_position();
    let state_size = state_el.size();
    window.window().dispatch_event(WindowEvent::PointerMoved {
        position: slint::LogicalPosition::new(
            state_pos.x + state_size.width / 2.0,
            state_pos.y + state_size.height / 2.0,
        ),
    });
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position: slint::LogicalPosition::new(
            state_pos.x + state_size.width / 2.0,
            state_pos.y + state_size.height / 2.0,
        ),
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: slint::LogicalPosition::new(
                state_pos.x + state_size.width / 2.0,
                state_pos.y + state_size.height / 2.0,
            ),
            button: PointerEventButton::Left,
        });
    dispatch_key_text(&window, "a");
    assert_eq!(window.get_person_state_index(), 0); // Alabama
    dispatch_key_text(&window, "V");
    assert_eq!(window.get_person_state_index(), 45); // Vermont (1st 'V' state)
    dispatch_key_text(&window, "z");
    assert_eq!(window.get_person_state_index(), 45); // unchanged
    // Close the State dropdown popup before clicking outside it.
    dispatch_key_text(&window, "\u{1b}");

    // + Add Vehicle focuses the new vehicle's Year input after layout timer fires.
    pointer_click_scrolling(&window, "+ Add Vehicle");
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(5));
    dispatch_key_text(&window, "1968");
    assert_eq!(
        window
            .get_person_vehicles()
            .row_data(0)
            .expect("vehicle row 0")
            .year
            .as_str(),
        "1968",
        "new Vehicle Year input should be focused after pressing + Add Vehicle"
    );

    // Tab through Make and Model, type lowercase/hyphenated values, and verify visible capitalization.
    dispatch_key_text(&window, "\t");
    dispatch_key_text(&window, "ford");
    dispatch_key_text(&window, "\t");
    dispatch_key_text(&window, "bel-air");
    dispatch_key_text(&window, "\t");
    assert_eq!(
        find_scrolling(&window, "Vehicle Make")
            .accessible_value()
            .as_deref(),
        Some("Ford"),
        "Vehicle Make visible input should auto-capitalize on Tab blur"
    );
    assert_eq!(
        find_scrolling(&window, "Vehicle Model")
            .accessible_value()
            .as_deref(),
        Some("Bel-Air"),
        "Vehicle Model visible input should auto-capitalize on Tab blur"
    );

    // + Add Booth focuses the new booth's Quantity input after layout timer fires.
    pointer_click_scrolling(&window, "+ Add Booth");
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(5));
    dispatch_key_text(&window, "2");
    assert_eq!(
        window
            .get_person_booths()
            .row_data(0)
            .expect("booth row 0")
            .quantity
            .as_str(),
        "21",
        "new Booth Quantity input should be focused after pressing + Add Booth"
    );

    // Tab to Company Name, type lowercase/hyphenated value, Tab out, and verify visible capitalization.
    dispatch_key_text(&window, "\t");
    dispatch_key_text(&window, "acme auto-parts");
    dispatch_key_text(&window, "\t");
    assert_eq!(
        find_scrolling(&window, "Company Name")
            .accessible_value()
            .as_deref(),
        Some("Acme Auto-Parts"),
        "Company Name visible input should auto-capitalize on Tab blur"
    );

    // Regression: shrink the window so "+ Add Booth" sits well past viewport_bottom when
    // scrolled to top, position it so its top edge peeks inside the ScrollView while its
    // vertical center is clipped below viewport_bottom, and verify pointer_click_scrolling
    // scrolls it into view and succeeds (whereas an un-scrolled click misses "+ Add Booth").
    let compact = slint::LogicalSize::new(900.0, 480.0);
    window.window().set_size(compact);
    window
        .window()
        .dispatch_event(WindowEvent::Resized { size: compact });
    let position_on_bottom_clip = |win: &AppWindow| {
        let btn = find_scrolling(win, "+ Add Booth");
        let (_, viewport_bottom) = common::person_dialog_viewport(win);
        let desired_top = viewport_bottom - 6.0;
        scroll_dialog_by(win, desired_top - btn.absolute_position().y);
        let clipped = ElementHandle::find_by_accessible_label(win, "+ Add Booth")
            .next()
            .expect("partially clipped + Add Booth should still be in accessibility tree");
        let clipped_top = clipped.absolute_position().y;
        let clipped_center = clipped_top + clipped.size().height / 2.0;
        assert!(
            clipped_top < viewport_bottom && clipped_center >= viewport_bottom,
            "expected + Add Booth to have top < viewport_bottom <= center (viewport_bottom={viewport_bottom}, top={clipped_top}, center={clipped_center})"
        );
        clipped
    };

    let _ = position_on_bottom_clip(&window);
    let booths_before = window.get_person_booths().row_count();
    pointer_click_scrolling(&window, "+ Add Booth");
    assert!(
        window.get_person_dialog_visible(),
        "person dialog should stay open when pointer_click_scrolling clicks + Add Booth"
    );
    assert_eq!(
        window.get_person_booths().row_count(),
        booths_before + 1,
        "pointer_click_scrolling must scroll partially clipped + Add Booth into view before clicking"
    );

    // Negative control: clicking the partially clipped button without scrolling misses it
    // (its center lands over the dialog footer instead of the ScrollView).
    let clipped = position_on_bottom_clip(&window);
    let booths_after = window.get_person_booths().row_count();
    common::click_element_center(&window, &clipped);
    assert_eq!(
        window.get_person_booths().row_count(),
        booths_after,
        "clicking partially clipped + Add Booth without scrolling should not add a booth"
    );

    secondary_tab_filter_dropdown_pointer_and_keyboard_flow();
}

fn secondary_tab_filter_dropdown_pointer_and_keyboard_flow() {
    use car_show_register::registration::{InitialItems, PersonInput, VehicleInput, create_person};

    init_testing();
    let dir = TempDir::new().expect("temp dir");
    let db_path = dir.path().join("filter-ui.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("create db");
    create_person(
        &mut db,
        &PersonInput {
            first_name: "Alice".to_string(),
            last_name: "Alpha".to_string(),
            street_address: "1 Main St".to_string(),
            city: "Town".to_string(),
            state: "IL".to_string(),
            zip: "60000".to_string(),
            phone: Some("5551112222".to_string()),
            email: Some("alice@example.com".to_string()),
            is_club_member: true,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1965,
                make: "Ford".to_string(),
                model: "Mustang".to_string(),
                is_featured: true,
            }],
            ..InitialItems::default()
        },
    )
    .expect("create p1");
    create_person(
        &mut db,
        &PersonInput {
            first_name: "Bob".to_string(),
            last_name: "Beta".to_string(),
            street_address: "2 Oak St".to_string(),
            city: "Town".to_string(),
            state: "IL".to_string(),
            zip: "60000".to_string(),
            phone: None,
            email: Some("bob@example.com".to_string()),
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1972,
                make: "Chevy".to_string(),
                model: "Camaro".to_string(),
                is_featured: false,
            }],
            ..InitialItems::default()
        },
    )
    .expect("create p2");
    db.close().expect("close db");

    let window = AppWindow::new().expect("AppWindow");
    let initial = slint::LogicalSize::new(960.0, 680.0);
    window.window().set_size(initial);
    window
        .window()
        .dispatch_event(WindowEvent::Resized { size: initial });
    let dialogs = Rc::new(StubDialogs {
        open_path: RefCell::new(Some(db_path)),
        save_path: RefCell::new(None),
        errors: RefCell::new(Vec::new()),
        ..StubDialogs::default()
    });
    let _controller = wire_app(&window, dialogs, Rc::new(|| {}));
    pointer_click(&window, "Open...");
    pointer_click(&window, "Vehicles");
    assert_eq!(window.get_vehicles_rows().row_count(), 2);

    // 1. Open Year filter via real filter icon click; type non-digit "196a8"; verify stripped in widget & Reset clears widget.
    pointer_click(&window, "Filter Year");
    assert!(window.get_filter_popup_visible());
    let min_input = ElementHandle::find_by_accessible_label(&window, "Minimum year")
        .find(|h| h.accessible_role() == Some(AccessibleRole::TextInput))
        .expect("Minimum year input");
    common::click_element_center(&window, &min_input);
    dispatch_key_text(&window, "196a8");
    assert_eq!(window.get_filter_year_min_text().as_str(), "1968");
    assert_eq!(
        min_input.accessible_value().unwrap_or_default().as_str(),
        "1968",
        "two-way binding must strip rejected non-digit directly in the TextInput"
    );
    assert_eq!(window.get_vehicles_rows().row_count(), 1);
    pointer_click(&window, "Reset filter");
    assert_eq!(window.get_filter_year_min_text().as_str(), "");
    assert_eq!(
        min_input.accessible_value().unwrap_or_default().as_str(),
        "",
        "Reset must clear the rendered Minimum year TextInput"
    );
    assert_eq!(window.get_vehicles_rows().row_count(), 2);

    // 2. Dismiss via Escape key.
    let esc: slint::SharedString = slint::platform::Key::Escape.into();
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: esc.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: esc });
    assert!(!window.get_filter_popup_visible());

    // 3. Open Make filter and click the real "Chevy" checkbox.
    pointer_click(&window, "Filter Make");
    assert!(window.get_filter_popup_visible());
    let chevy = ElementHandle::find_by_accessible_label(&window, "Chevy")
        .find(|h| h.accessible_role() == Some(AccessibleRole::Checkbox))
        .expect("Chevy checkbox");
    common::click_element_center(&window, &chevy);
    assert!(window.get_vehicles_filter_make_active());
    assert_eq!(window.get_vehicles_rows().row_count(), 1);

    // 4. Click outside backdrop to dismiss.
    let outside = slint::LogicalPosition::new(8.0, 8.0);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: outside });
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position: outside,
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: outside,
            button: PointerEventButton::Left,
        });
    assert!(!window.get_filter_popup_visible());

    // 5. Open Member filter and click "Yes" option.
    pointer_click(&window, "Filter Member");
    assert!(window.get_filter_popup_visible());
    pointer_click(&window, "Yes");
    assert!(window.get_vehicles_filter_member_active());
    assert_eq!(window.get_vehicles_rows().row_count(), 0);
    assert_eq!(
        window.get_vehicles_empty_message().as_str(),
        "No matching records."
    );

    about_tab_layout_tooltips_license_modal_and_links();
}

fn about_tab_layout_tooltips_license_modal_and_links() {
    init_testing();
    let temp = TempDir::new().expect("temp dir");
    let db_path = temp.path().join("about.sqlite");
    ShowDatabase::create_new(&db_path)
        .expect("create db")
        .close()
        .expect("close db");

    let window = create_window();
    let dialogs = Rc::new(StubDialogs {
        open_path: RefCell::new(Some(db_path)),
        ..StubDialogs::default()
    });
    let controller = wire_app(&window, dialogs.clone(), Rc::new(|| {}));

    pointer_click(&window, "Open...");
    assert_eq!(window.get_active_view().as_str(), "main");

    let tab_labels = [
        "Configuration",
        "People",
        "Owners",
        "Vehicles",
        "Vendors",
        "Shirts",
        "Cards",
        "Import/Export",
        "About",
    ];
    for width in [820.0_f32, 900.0_f32] {
        let size = slint::LogicalSize::new(width, 640.0);
        window.window().set_size(size);
        window
            .window()
            .dispatch_event(WindowEvent::Resized { size });
        let mut prev_right = 0.0_f32;
        for label in tab_labels {
            let tab = ElementHandle::find_by_accessible_label(&window, label)
                .find(|h| h.accessible_role() == Some(AccessibleRole::Tab))
                .unwrap_or_else(|| panic!("missing '{label}' tab"));
            let pos = tab.absolute_position();
            let tab_size = tab.size();
            assert!(
                pos.x >= prev_right - 0.5,
                "tab '{label}' overlaps previous tab at width {width}: x={} < prev_right={prev_right}",
                pos.x
            );
            assert!(
                pos.x + tab_size.width <= width + 0.5,
                "tab '{label}' overflows window width {width}: right={}",
                pos.x + tab_size.width
            );
            prev_right = pos.x + tab_size.width;
        }
    }

    assert_role_hover_tooltip(
        &window,
        "About",
        &window.get_about_tab_tooltip(),
        AccessibleRole::Tab,
    );
    pointer_click(&window, "About");
    assert_eq!(window.get_active_tab_index(), 8);
    assert_eq!(window.get_active_tab_label().as_str(), "About");

    assert_hover_tooltip(
        &window,
        "View License",
        &window.get_about_view_license_tooltip(),
    );
    assert_hover_tooltip(
        &window,
        "Find the current and previous releases on GitHub",
        &window.get_about_releases_link_tooltip(),
    );
    assert_hover_tooltip(
        &window,
        "Open an issue",
        &window.get_about_issues_link_tooltip(),
    );

    // Open and close the full license modal.
    pointer_click(&window, "View License");
    assert!(window.get_license_modal_visible());
    assert_eq!(
        window.get_license_modal_text().as_str(),
        include_str!("../LICENSE")
    );
    pointer_click(&window, "Close");
    assert!(!window.get_license_modal_visible());

    // Activating links invokes open_url with exact GitHub URLs.
    pointer_click(&window, "Find the current and previous releases on GitHub");
    pointer_click(&window, "Open an issue");
    assert_eq!(
        *dialogs.opened_urls.borrow(),
        vec![
            car_show_register::dialogs::RELEASES_URL.to_string(),
            car_show_register::dialogs::ISSUES_URL.to_string(),
        ]
    );

    // Link open failure displays the in-window error modal and keeps DB open.
    *dialogs.next_open_url_result.borrow_mut() = Err("handler unavailable".to_string());
    pointer_click(&window, "Open an issue");
    assert!(window.get_error_modal_visible());
    let msg = window.get_error_modal_message().to_string();
    assert!(msg.contains(car_show_register::dialogs::ISSUES_URL));
    assert!(msg.contains("handler unavailable"));
    assert!(controller.has_active_database());
    pointer_click(&window, "OK");
    assert!(!window.get_error_modal_visible());
}
