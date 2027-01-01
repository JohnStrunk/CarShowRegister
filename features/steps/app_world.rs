use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use car_show_register::app::{AppController, AppWindow, wire_app};
use car_show_register::cards::WindshieldCardDeck;
use car_show_register::csv_import::{
    CsvImportError, CsvImportSession, CsvImportSummary, ParsedCsvRow,
};
use car_show_register::dialogs::{DialogMode, FileFilter, SystemDialogs};
use car_show_register::print_backend::PrintOutcome;
use car_show_register::registration::{PersonRegistration, ShowPrices};
use car_show_register::reports::PaginatedReport;
use car_show_register::storage::{ShowDatabase, StorageError};
use slint::ComponentHandle;
use slint::platform::WindowEvent;
use tempfile::TempDir;

thread_local! {
    static SLINT_TESTING_READY: Cell<bool> = const { Cell::new(false) };
}

pub fn ensure_slint_testing_backend() {
    SLINT_TESTING_READY.with(|ready| {
        if !ready.get() {
            i_slint_backend_testing::init_no_event_loop();
            ready.set(true);
        }
    });
}

#[derive(Debug, Clone)]
pub struct RecordedDialogCall {
    pub mode: DialogMode,
    pub filters: Vec<FileFilter>,
}

#[derive(Debug, Clone)]
pub struct RecordedCsvSaveCall {
    pub filters: Vec<FileFilter>,
    pub default_file_name: String,
}

pub struct FakeDialogs {
    pub next_open: RefCell<Option<PathBuf>>,
    pub next_save: RefCell<Option<PathBuf>>,
    pub next_csv_open: RefCell<Option<PathBuf>>,
    pub next_csv_save: RefCell<Option<PathBuf>>,
    pub calls: RefCell<Vec<RecordedDialogCall>>,
    pub csv_open_calls: RefCell<Vec<Vec<FileFilter>>>,
    pub csv_save_calls: RefCell<Vec<RecordedCsvSaveCall>>,
    pub errors: RefCell<Vec<String>>,
    pub printed_reports: RefCell<Vec<PaginatedReport>>,
    pub printed_cards: RefCell<Vec<WindshieldCardDeck>>,
    pub next_print_result: RefCell<Result<PrintOutcome, String>>,
    pub opened_urls: RefCell<Vec<String>>,
    pub next_open_url_result: RefCell<Result<(), String>>,
}

impl Default for FakeDialogs {
    fn default() -> Self {
        Self {
            next_open: RefCell::new(None),
            next_save: RefCell::new(None),
            next_csv_open: RefCell::new(None),
            next_csv_save: RefCell::new(None),
            calls: RefCell::new(Vec::new()),
            csv_open_calls: RefCell::new(Vec::new()),
            csv_save_calls: RefCell::new(Vec::new()),
            errors: RefCell::new(Vec::new()),
            printed_reports: RefCell::new(Vec::new()),
            printed_cards: RefCell::new(Vec::new()),
            next_print_result: RefCell::new(Ok(PrintOutcome::Printed)),
            opened_urls: RefCell::new(Vec::new()),
            next_open_url_result: RefCell::new(Ok(())),
        }
    }
}

impl SystemDialogs for FakeDialogs {
    fn open_sqlite_file(&self, filters: &[FileFilter]) -> Option<PathBuf> {
        self.calls.borrow_mut().push(RecordedDialogCall {
            mode: DialogMode::Open,
            filters: filters.to_vec(),
        });
        self.next_open.borrow_mut().take()
    }

    fn save_sqlite_file(&self, filters: &[FileFilter]) -> Option<PathBuf> {
        self.calls.borrow_mut().push(RecordedDialogCall {
            mode: DialogMode::Save,
            filters: filters.to_vec(),
        });
        self.next_save.borrow_mut().take()
    }

    fn open_csv_file(&self, filters: &[FileFilter]) -> Option<PathBuf> {
        self.csv_open_calls.borrow_mut().push(filters.to_vec());
        self.next_csv_open.borrow_mut().take()
    }

    fn save_csv_file(&self, filters: &[FileFilter], default_file_name: &str) -> Option<PathBuf> {
        self.csv_save_calls.borrow_mut().push(RecordedCsvSaveCall {
            filters: filters.to_vec(),
            default_file_name: default_file_name.to_string(),
        });
        self.next_csv_save.borrow_mut().take()
    }

    fn show_error(&self, message: &str) {
        self.errors.borrow_mut().push(message.to_string());
    }

    fn print_report(&self, report: &PaginatedReport) -> Result<PrintOutcome, String> {
        self.printed_reports.borrow_mut().push(report.clone());
        self.next_print_result.borrow().clone()
    }

    fn print_cards(&self, deck: &WindshieldCardDeck) -> Result<PrintOutcome, String> {
        self.printed_cards.borrow_mut().push(deck.clone());
        self.next_print_result.borrow().clone()
    }

    fn open_url(&self, url: &str) -> Result<(), String> {
        self.opened_urls.borrow_mut().push(url.to_string());
        self.next_open_url_result.borrow().clone()
    }
}

pub struct AppWorld {
    pub temp_dir: Option<TempDir>,
    pub existing_file: Option<PathBuf>,
    pub existing_bytes: Option<Vec<u8>>,
    pub target_path: Option<PathBuf>,
    pub open_result: Option<Result<ShowDatabase, StorageError>>,
    pub create_result: Option<Result<ShowDatabase, StorageError>>,
    pub created_db_path: Option<PathBuf>,
    pub active_db: Option<ShowDatabase>,
    pub active_person_id: Option<i64>,
    pub last_reg: Option<PersonRegistration>,
    pub expected_prices: Option<ShowPrices>,
    pub observed_prices: Option<ShowPrices>,
    pub expected_next_car_number: Option<i64>,
    pub check_count: usize,
    pub car_numbers: Vec<i64>,
    pub prop_failures: Vec<String>,
    pub dialogs: Rc<FakeDialogs>,
    pub exit_requested: Rc<Cell<bool>>,
    pub window: Option<AppWindow>,
    pub controller: Option<AppController>,
    pub exit_completed: bool,
    pub last_hovered_label: Option<String>,
    pub last_report: Option<PaginatedReport>,
    pub last_cards: Option<WindshieldCardDeck>,
    pub csv_export_target: Option<PathBuf>,
    pub csv_prop_failures: Vec<String>,
    pub imp_parsed_rows: Vec<ParsedCsvRow>,
    pub imp_error: Option<CsvImportError>,
    pub imp_session: Option<CsvImportSession>,
    pub imp_summary: Option<CsvImportSummary>,
    pub imp_prop_failures: Vec<String>,
    pub imp_db_path: Option<PathBuf>,
}

impl Default for AppWorld {
    fn default() -> Self {
        Self {
            temp_dir: None,
            existing_file: None,
            existing_bytes: None,
            target_path: None,
            open_result: None,
            create_result: None,
            created_db_path: None,
            active_db: None,
            active_person_id: None,
            last_reg: None,
            expected_prices: None,
            observed_prices: None,
            expected_next_car_number: None,
            check_count: 0,
            car_numbers: Vec::new(),
            prop_failures: Vec::new(),
            dialogs: Rc::new(FakeDialogs::default()),
            exit_requested: Rc::new(Cell::new(false)),
            window: None,
            controller: None,
            exit_completed: false,
            last_hovered_label: None,
            last_report: None,
            last_cards: None,
            csv_export_target: None,
            csv_prop_failures: Vec::new(),
            imp_parsed_rows: Vec::new(),
            imp_error: None,
            imp_session: None,
            imp_summary: None,
            imp_prop_failures: Vec::new(),
            imp_db_path: None,
        }
    }
}

impl AppWorld {
    pub fn ensure_temp_dir(&mut self) -> &Path {
        if self.temp_dir.is_none() {
            self.temp_dir = Some(TempDir::new().expect("failed to create temp directory"));
        }
        self.temp_dir.as_ref().expect("temp dir set").path()
    }

    pub fn init_app(&mut self) {
        ensure_slint_testing_backend();
        let window = AppWindow::new().expect("failed to instantiate AppWindow");
        let initial_size = slint::LogicalSize::new(900.0, 640.0);
        window.window().set_size(initial_size);
        window
            .window()
            .dispatch_event(WindowEvent::Resized { size: initial_size });
        let dialogs: Rc<dyn SystemDialogs> = self.dialogs.clone();
        let exit_flag = self.exit_requested.clone();
        let on_exit: Rc<dyn Fn()> = Rc::new(move || {
            exit_flag.set(true);
        });
        let controller = wire_app(&window, dialogs, on_exit);
        self.window = Some(window);
        self.controller = Some(controller);
    }

    pub fn window(&self) -> &AppWindow {
        self.window
            .as_ref()
            .expect("AppWindow must be initialized before assertion")
    }

    pub fn controller(&self) -> &AppController {
        self.controller
            .as_ref()
            .expect("AppController must be initialized before assertion")
    }
}

pub use crate::common::{click_element_center, scroll_person_dialog_to_element};
