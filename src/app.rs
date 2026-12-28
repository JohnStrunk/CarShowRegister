use std::cell::RefCell;
use std::rc::Rc;

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::config_form::{ConfigField, ConfigFormState};
use crate::dialogs::{SystemDialogs, database_file_filters};
use crate::people_table::{PeopleSortColumn, PeopleTableState, PersonRowData};
use crate::registration::{
    RegistrationError, ShowPrices, get_next_car_number, get_show_prices, list_people,
    update_show_prices,
};
use crate::storage::{ShowDatabase, StorageError};

slint::include_modules!();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingLeaveAction {
    CloseDatabase,
    SwitchTab(i32),
    Exit,
}

/// Application controller holding the active show database handle.
pub struct AppController {
    active_db: Rc<RefCell<Option<ShowDatabase>>>,
}

impl AppController {
    /// Returns true if a show database is currently open.
    pub fn has_active_database(&self) -> bool {
        self.active_db.borrow().is_some()
    }

    /// Returns the active show database path if one is open.
    pub fn active_database_path(&self) -> Option<String> {
        self.active_db
            .borrow()
            .as_ref()
            .map(|db| db.path().display().to_string())
    }

    /// Reads the current show unit prices from the active database.
    pub fn current_show_prices(&self) -> Result<ShowPrices, RegistrationError> {
        let borrow = self.active_db.borrow();
        let db = borrow.as_ref().ok_or(StorageError::NoActiveDatabase)?;
        get_show_prices(db)
    }

    /// Updates the active show database `user_version` immediately on disk.
    pub fn set_user_version(&self, version: i64) -> Result<(), StorageError> {
        let borrow = self.active_db.borrow();
        let db = borrow.as_ref().ok_or(StorageError::NoActiveDatabase)?;
        db.set_user_version(version)
    }

    /// Executes a SQL batch on the active show database.
    pub fn execute_sql(&self, sql: &str) -> Result<(), StorageError> {
        let borrow = self.active_db.borrow();
        let db = borrow.as_ref().ok_or(StorageError::NoActiveDatabase)?;
        db.connection().execute_batch(sql)?;
        Ok(())
    }
}

fn clear_tooltip(window: &AppWindow) {
    window.set_tooltip_visible(false);
    window.set_active_tooltip("".into());
}

fn show_error_modal(window: &AppWindow, message: String) {
    clear_tooltip(window);
    window.set_error_modal_message(message.into());
    window.set_error_modal_visible(true);
}

fn tab_label(index: i32) -> Option<&'static str> {
    match index {
        0 => Some("Configuration"),
        1 => Some("People"),
        _ => None,
    }
}

fn load_people_rows(db: &ShowDatabase) -> Result<Vec<PersonRowData>, RegistrationError> {
    Ok(list_people(db)?
        .iter()
        .map(PersonRowData::from_registration)
        .collect())
}

fn sync_people_to_window(window: &AppWindow, state: &PeopleTableState) {
    let rows: Vec<PeopleTableRow> = state
        .rows()
        .iter()
        .map(|row| PeopleTableRow {
            id: row.id.to_string().into(),
            name: row.display_name.clone().into(),
            is_club_member: row.is_club_member,
            cars: row.car_count.to_string().into(),
            booths: row.booth_count.to_string().into(),
            tshirts: row.tshirt_count.to_string().into(),
            owed: row.owed_text.clone().into(),
            paid: row.paid_text.clone().into(),
            due: row.due_text.clone().into(),
            due_overpaid: row.is_overpaid,
        })
        .collect();
    window.set_people_rows(ModelRc::new(VecModel::from(rows)));
    window.set_people_sort_column(state.sort_column().index());
    window.set_people_sort_ascending(state.sort_direction().is_ascending());
}

fn reload_people_from_db(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    people_state: &Rc<RefCell<PeopleTableState>>,
) {
    let rows_result = {
        let borrow = active_db.borrow();
        let Some(db) = borrow.as_ref() else {
            return;
        };
        load_people_rows(db)
    };
    match rows_result {
        Ok(rows) => {
            let mut state = people_state.borrow_mut();
            state.set_rows(rows);
            sync_people_to_window(window, &state);
        }
        Err(err) => {
            show_error_modal(window, err.to_string());
        }
    }
}

fn apply_tab_switch(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    people_state: &Rc<RefCell<PeopleTableState>>,
    index: i32,
    reload_people: bool,
) {
    if let Some(label) = tab_label(index) {
        if index == 1 && reload_people {
            reload_people_from_db(window, active_db, people_state);
        }
        window.set_active_tab_index(index);
        window.set_active_tab_label(label.into());
        clear_tooltip(window);
    }
}

fn get_field_text_from_window(window: &AppWindow, field: ConfigField) -> String {
    match field {
        ConfigField::MemberVehicle => window.get_config_member_fee().to_string(),
        ConfigField::NonMemberVehicle => window.get_config_non_member_fee().to_string(),
        ConfigField::BoothSpace => window.get_config_booth_fee().to_string(),
        ConfigField::TShirtS => window.get_config_tshirt_s().to_string(),
        ConfigField::TShirtM => window.get_config_tshirt_m().to_string(),
        ConfigField::TShirtL => window.get_config_tshirt_l().to_string(),
        ConfigField::TShirtXl => window.get_config_tshirt_xl().to_string(),
        ConfigField::TShirtXxl => window.get_config_tshirt_xxl().to_string(),
        ConfigField::TShirtXxxl => window.get_config_tshirt_xxxl().to_string(),
    }
}

fn sync_field_text(window: &AppWindow, field: ConfigField, value: &str) {
    match field {
        ConfigField::MemberVehicle => window.set_config_member_fee(value.into()),
        ConfigField::NonMemberVehicle => window.set_config_non_member_fee(value.into()),
        ConfigField::BoothSpace => window.set_config_booth_fee(value.into()),
        ConfigField::TShirtS => window.set_config_tshirt_s(value.into()),
        ConfigField::TShirtM => window.set_config_tshirt_m(value.into()),
        ConfigField::TShirtL => window.set_config_tshirt_l(value.into()),
        ConfigField::TShirtXl => window.set_config_tshirt_xl(value.into()),
        ConfigField::TShirtXxl => window.set_config_tshirt_xxl(value.into()),
        ConfigField::TShirtXxxl => window.set_config_tshirt_xxxl(value.into()),
    }
}

fn sync_field_invalid(window: &AppWindow, field: ConfigField, invalid: bool) {
    match field {
        ConfigField::MemberVehicle => window.set_config_member_fee_invalid(invalid),
        ConfigField::NonMemberVehicle => window.set_config_non_member_fee_invalid(invalid),
        ConfigField::BoothSpace => window.set_config_booth_fee_invalid(invalid),
        ConfigField::TShirtS => window.set_config_tshirt_s_invalid(invalid),
        ConfigField::TShirtM => window.set_config_tshirt_m_invalid(invalid),
        ConfigField::TShirtL => window.set_config_tshirt_l_invalid(invalid),
        ConfigField::TShirtXl => window.set_config_tshirt_xl_invalid(invalid),
        ConfigField::TShirtXxl => window.set_config_tshirt_xxl_invalid(invalid),
        ConfigField::TShirtXxxl => window.set_config_tshirt_xxxl_invalid(invalid),
    }
}

fn sync_form_to_window(window: &AppWindow, form: &ConfigFormState) {
    for field in ConfigField::ALL {
        sync_field_text(window, field, form.text(field));
        sync_field_invalid(window, field, form.is_invalid(field));
    }
    window.set_config_next_car_number(form.next_car_number().to_string().into());
    window.set_has_unsaved_changes(form.is_dirty());
}

fn sync_status_to_window(window: &AppWindow, form: &ConfigFormState) {
    for field in ConfigField::ALL {
        sync_field_invalid(window, field, form.is_invalid(field));
    }
    window.set_has_unsaved_changes(form.is_dirty());
}

fn activate_database(
    window: &AppWindow,
    dialogs: &dyn SystemDialogs,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    form_state: &Rc<RefCell<ConfigFormState>>,
    people_state: &Rc<RefCell<PeopleTableState>>,
    pending_action: &Rc<RefCell<Option<PendingLeaveAction>>>,
    db: ShowDatabase,
) {
    let prices = match get_show_prices(&db) {
        Ok(prices) => prices,
        Err(err) => {
            let _ = db.close();
            dialogs.show_error(&err.to_string());
            return;
        }
    };
    let next_car_number = match get_next_car_number(&db) {
        Ok(next) => next,
        Err(err) => {
            let _ = db.close();
            dialogs.show_error(&err.to_string());
            return;
        }
    };
    let people_rows = match load_people_rows(&db) {
        Ok(rows) => rows,
        Err(err) => {
            let _ = db.close();
            dialogs.show_error(&err.to_string());
            return;
        }
    };

    let display_path = db.path().display().to_string();
    *active_db.borrow_mut() = Some(db);
    *pending_action.borrow_mut() = None;

    let form = ConfigFormState::from_db(prices, next_car_number);
    sync_form_to_window(window, &form);
    *form_state.borrow_mut() = form;

    {
        let mut people = people_state.borrow_mut();
        people.reset();
        people.set_rows(people_rows);
        sync_people_to_window(window, &people);
    }

    window.set_active_database_path(display_path.into());
    window.set_active_tab_index(0);
    window.set_active_tab_label("Configuration".into());
    window.set_unsaved_modal_visible(false);
    window.set_error_modal_visible(false);
    window.set_error_modal_message("".into());
    window.set_active_view("main".into());
    clear_tooltip(window);
}

fn reset_to_launch(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    form_state: &Rc<RefCell<ConfigFormState>>,
    people_state: &Rc<RefCell<PeopleTableState>>,
    pending_action: &Rc<RefCell<Option<PendingLeaveAction>>>,
) {
    if let Some(db) = active_db.borrow_mut().take() {
        let _ = db.close();
    }
    *pending_action.borrow_mut() = None;
    let form = ConfigFormState::default();
    sync_form_to_window(window, &form);
    *form_state.borrow_mut() = form;

    {
        let mut people = people_state.borrow_mut();
        people.reset();
        sync_people_to_window(window, &people);
    }

    window.set_active_database_path("".into());
    window.set_active_tab_index(0);
    window.set_active_tab_label("Configuration".into());
    window.set_unsaved_modal_visible(false);
    window.set_error_modal_visible(false);
    window.set_error_modal_message("".into());
    window.set_active_view("launch".into());
    clear_tooltip(window);
}

fn try_save_config(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    form_state: &Rc<RefCell<ConfigFormState>>,
    people_state: &Rc<RefCell<PeopleTableState>>,
) -> bool {
    let prices = {
        let form = form_state.borrow();
        match form.validate_all() {
            Ok(prices) => prices,
            Err(invalid_fields) => {
                let msg = ConfigFormState::format_validation_error(&invalid_fields);
                show_error_modal(window, msg);
                return false;
            }
        }
    };

    let save_result = {
        let mut db_borrow = active_db.borrow_mut();
        match db_borrow.as_mut() {
            Some(db) => update_show_prices(db, &prices),
            None => Err(RegistrationError::Storage(StorageError::NoActiveDatabase)),
        }
    };

    match save_result {
        Ok(()) => {
            let mut form = form_state.borrow_mut();
            form.commit_saved(prices);
            sync_form_to_window(window, &form);
            drop(form);
            reload_people_from_db(window, active_db, people_state);
            true
        }
        Err(err) => {
            show_error_modal(window, err.to_string());
            false
        }
    }
}

fn execute_leave_action(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    form_state: &Rc<RefCell<ConfigFormState>>,
    people_state: &Rc<RefCell<PeopleTableState>>,
    pending_action: &Rc<RefCell<Option<PendingLeaveAction>>>,
    on_exit: &Rc<dyn Fn()>,
    action: PendingLeaveAction,
) {
    match action {
        PendingLeaveAction::CloseDatabase => {
            reset_to_launch(window, active_db, form_state, people_state, pending_action);
        }
        PendingLeaveAction::SwitchTab(index) => {
            apply_tab_switch(window, active_db, people_state, index, true);
        }
        PendingLeaveAction::Exit => {
            on_exit();
            let _ = window.hide();
        }
    }
}

/// Wires `AppWindow` callbacks to `show-storage`, `registration-core`, `SystemDialogs`, and an exit handler.
pub fn wire_app(
    window: &AppWindow,
    dialogs: Rc<dyn SystemDialogs>,
    on_exit: Rc<dyn Fn()>,
) -> AppController {
    let active_db = Rc::new(RefCell::new(None));
    let form_state = Rc::new(RefCell::new(ConfigFormState::default()));
    let people_state = Rc::new(RefCell::new(PeopleTableState::default()));
    let pending_action = Rc::new(RefCell::new(None));

    {
        let window_weak = window.as_weak();
        let dialogs = dialogs.clone();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let people_state = people_state.clone();
        let pending_action = pending_action.clone();
        window.on_open_clicked(move || {
            let filters = database_file_filters();
            let Some(path) = dialogs.open_sqlite_file(&filters) else {
                return;
            };
            match ShowDatabase::open_existing(&path) {
                Ok(db) => {
                    if let Some(window) = window_weak.upgrade() {
                        activate_database(
                            &window,
                            dialogs.as_ref(),
                            &active_db,
                            &form_state,
                            &people_state,
                            &pending_action,
                            db,
                        );
                    }
                }
                Err(err) => {
                    dialogs.show_error(&err.to_string());
                }
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let dialogs = dialogs.clone();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let people_state = people_state.clone();
        let pending_action = pending_action.clone();
        window.on_new_clicked(move || {
            let filters = database_file_filters();
            let Some(path) = dialogs.save_sqlite_file(&filters) else {
                return;
            };
            match ShowDatabase::create_new(&path) {
                Ok(db) => {
                    if let Some(window) = window_weak.upgrade() {
                        activate_database(
                            &window,
                            dialogs.as_ref(),
                            &active_db,
                            &form_state,
                            &people_state,
                            &pending_action,
                            db,
                        );
                    }
                }
                Err(err) => {
                    dialogs.show_error(&err.to_string());
                }
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_field_edited(move |index, value| {
            let Some(field) = ConfigField::from_index(index) else {
                return;
            };
            let mut form = form_state.borrow_mut();
            let text = value.to_string();
            form.set_field(field, text.clone());
            if let Some(window) = window_weak.upgrade() {
                if get_field_text_from_window(&window, field) != text {
                    sync_field_text(&window, field, &text);
                }
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_field_blur(move |index| {
            let Some(field) = ConfigField::from_index(index) else {
                return;
            };
            let mut form = form_state.borrow_mut();
            form.normalize_field_on_blur(field);
            if let Some(window) = window_weak.upgrade() {
                sync_field_text(&window, field, form.text(field));
                sync_status_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let people_state = people_state.clone();
        window.on_config_save_clicked(move || {
            if let Some(window) = window_weak.upgrade() {
                let _ = try_save_config(&window, &active_db, &form_state, &people_state);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let people_state = people_state.clone();
        window.on_people_header_clicked(move |index| {
            let Some(column) = PeopleSortColumn::from_index(index) else {
                return;
            };
            let mut state = people_state.borrow_mut();
            state.click_header(column);
            if let Some(window) = window_weak.upgrade() {
                sync_people_to_window(&window, &state);
            }
        });
    }

    window.on_add_person_clicked(|| {
        // Inactive placeholder button; adding people is not enabled yet.
    });

    {
        let window_weak = window.as_weak();
        let form_state = form_state.clone();
        window.on_config_reset_clicked(move || {
            let mut form = form_state.borrow_mut();
            form.reset();
            if let Some(window) = window_weak.upgrade() {
                sync_form_to_window(&window, &form);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let people_state = people_state.clone();
        let pending_action = pending_action.clone();
        window.on_close_database_clicked(move || {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            if form_state.borrow().is_dirty() {
                *pending_action.borrow_mut() = Some(PendingLeaveAction::CloseDatabase);
                clear_tooltip(&window);
                window.set_unsaved_modal_visible(true);
            } else {
                reset_to_launch(
                    &window,
                    &active_db,
                    &form_state,
                    &people_state,
                    &pending_action,
                );
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let people_state = people_state.clone();
        let pending_action = pending_action.clone();
        window.on_request_tab_switch(move |index| {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            if index == window.get_active_tab_index() {
                return;
            }
            if form_state.borrow().is_dirty() {
                *pending_action.borrow_mut() = Some(PendingLeaveAction::SwitchTab(index));
                clear_tooltip(&window);
                window.set_unsaved_modal_visible(true);
            } else {
                apply_tab_switch(&window, &active_db, &people_state, index, true);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let pending_action = pending_action.clone();
        window.on_unsaved_cancel_clicked(move || {
            *pending_action.borrow_mut() = None;
            if let Some(window) = window_weak.upgrade() {
                window.set_unsaved_modal_visible(false);
                clear_tooltip(&window);
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let people_state = people_state.clone();
        let pending_action = pending_action.clone();
        let on_exit = on_exit.clone();
        window.on_unsaved_discard_clicked(move || {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            window.set_unsaved_modal_visible(false);
            clear_tooltip(&window);
            let action = pending_action.borrow_mut().take();
            {
                let mut form = form_state.borrow_mut();
                form.reset();
                sync_form_to_window(&window, &form);
            }
            if let Some(action) = action {
                execute_leave_action(
                    &window,
                    &active_db,
                    &form_state,
                    &people_state,
                    &pending_action,
                    &on_exit,
                    action,
                );
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let people_state = people_state.clone();
        let pending_action = pending_action.clone();
        let on_exit = on_exit.clone();
        window.on_unsaved_save_clicked(move || {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            window.set_unsaved_modal_visible(false);
            clear_tooltip(&window);
            let action = pending_action.borrow_mut().take();
            if try_save_config(&window, &active_db, &form_state, &people_state)
                && let Some(action) = action
            {
                if let PendingLeaveAction::SwitchTab(index) = action {
                    // `try_save_config` already refreshed the People table.
                    apply_tab_switch(&window, &active_db, &people_state, index, false);
                } else {
                    execute_leave_action(
                        &window,
                        &active_db,
                        &form_state,
                        &people_state,
                        &pending_action,
                        &on_exit,
                        action,
                    );
                }
            }
        });
    }

    {
        let window_weak = window.as_weak();
        window.on_error_modal_dismissed(move || {
            if let Some(window) = window_weak.upgrade() {
                window.set_error_modal_visible(false);
                window.set_error_modal_message("".into());
                clear_tooltip(&window);
            }
        });
    }

    {
        let on_exit = on_exit.clone();
        window.on_exit_clicked(move || {
            on_exit();
        });
    }

    {
        let window_weak = window.as_weak();
        let active_db = active_db.clone();
        let form_state = form_state.clone();
        let pending_action = pending_action.clone();
        let on_exit = on_exit.clone();
        window.window().on_close_requested(move || {
            if let Some(window) = window_weak.upgrade()
                && (window.get_error_modal_visible() || window.get_unsaved_modal_visible())
            {
                return slint::CloseRequestResponse::KeepWindowShown;
            }
            if active_db.borrow().is_some() && form_state.borrow().is_dirty() {
                *pending_action.borrow_mut() = Some(PendingLeaveAction::Exit);
                if let Some(window) = window_weak.upgrade() {
                    clear_tooltip(&window);
                    window.set_unsaved_modal_visible(true);
                }
                slint::CloseRequestResponse::KeepWindowShown
            } else {
                on_exit();
                slint::CloseRequestResponse::HideWindow
            }
        });
    }

    AppController { active_db }
}
