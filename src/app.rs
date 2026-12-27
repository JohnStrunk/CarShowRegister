use std::cell::RefCell;
use std::rc::Rc;

use crate::dialogs::{SystemDialogs, database_file_filters};
use crate::storage::{ShowDatabase, StorageError};

slint::include_modules!();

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

    /// Updates the active show database `user_version` immediately on disk.
    pub fn set_user_version(&self, version: i64) -> Result<(), StorageError> {
        let borrow = self.active_db.borrow();
        let db = borrow.as_ref().ok_or(StorageError::NoActiveDatabase)?;
        db.set_user_version(version)
    }
}

fn activate_database(
    window: &AppWindow,
    active_db: &Rc<RefCell<Option<ShowDatabase>>>,
    db: ShowDatabase,
) {
    let display_path = db.path().display().to_string();
    *active_db.borrow_mut() = Some(db);
    window.set_active_database_path(display_path.into());
    window.set_active_view("main".into());
    window.set_tooltip_visible(false);
    window.set_active_tooltip("".into());
}

fn reset_to_launch(window: &AppWindow, active_db: &Rc<RefCell<Option<ShowDatabase>>>) {
    if let Some(db) = active_db.borrow_mut().take() {
        let _ = db.close();
    }
    window.set_active_database_path("".into());
    window.set_active_view("launch".into());
    window.set_tooltip_visible(false);
    window.set_active_tooltip("".into());
}

/// Wires `AppWindow` callbacks to `show-storage`, `SystemDialogs`, and an exit handler.
pub fn wire_app(
    window: &AppWindow,
    dialogs: Rc<dyn SystemDialogs>,
    on_exit: Rc<dyn Fn()>,
) -> AppController {
    let active_db = Rc::new(RefCell::new(None));

    {
        let window_weak = window.as_weak();
        let dialogs = dialogs.clone();
        let active_db = active_db.clone();
        window.on_open_clicked(move || {
            let filters = database_file_filters();
            let Some(path) = dialogs.open_sqlite_file(&filters) else {
                return;
            };
            match ShowDatabase::open_existing(&path) {
                Ok(db) => {
                    if let Some(window) = window_weak.upgrade() {
                        activate_database(&window, &active_db, db);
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
        window.on_new_clicked(move || {
            let filters = database_file_filters();
            let Some(path) = dialogs.save_sqlite_file(&filters) else {
                return;
            };
            match ShowDatabase::create_new(&path) {
                Ok(db) => {
                    if let Some(window) = window_weak.upgrade() {
                        activate_database(&window, &active_db, db);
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
        let active_db = active_db.clone();
        window.on_close_database_clicked(move || {
            if let Some(window) = window_weak.upgrade() {
                reset_to_launch(&window, &active_db);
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
        let on_exit = on_exit.clone();
        window.window().on_close_requested(move || {
            on_exit();
            slint::CloseRequestResponse::HideWindow
        });
    }

    AppController { active_db }
}
