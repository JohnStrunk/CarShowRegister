use std::path::PathBuf;

use crate::print_backend::{PrintOutcome, print_report_native};
use crate::reports::PaginatedReport;

/// Display name for the primary SQLite database file filter.
pub const SQLITE_FILTER_NAME: &str = "SQLite Databases";
/// Allowed extensions for the primary SQLite database file filter.
pub const SQLITE_FILTER_EXTENSIONS: &[&str] = &["sqlite"];
/// Display name for the fallback all-files filter.
pub const ALL_FILES_FILTER_NAME: &str = "All Files";
/// Allowed extensions for the fallback all-files filter.
pub const ALL_FILES_FILTER_EXTENSIONS: &[&str] = &["*"];

/// Mode of a file-dialog request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogMode {
    Open,
    Save,
}

/// Metadata describing one file-dialog filter entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

/// Returns the standard filters for show database open and save dialogs.
pub fn database_file_filters() -> Vec<FileFilter> {
    vec![
        FileFilter {
            name: SQLITE_FILTER_NAME.to_string(),
            extensions: SQLITE_FILTER_EXTENSIONS
                .iter()
                .map(|ext| (*ext).to_string())
                .collect(),
        },
        FileFilter {
            name: ALL_FILES_FILTER_NAME.to_string(),
            extensions: ALL_FILES_FILTER_EXTENSIONS
                .iter()
                .map(|ext| (*ext).to_string())
                .collect(),
        },
    ]
}

/// Abstraction over native OS file dialogs, alerts, and report printing for testing.
pub trait SystemDialogs {
    /// Opens a native single-file Open dialog with the provided filters.
    fn open_sqlite_file(&self, filters: &[FileFilter]) -> Option<PathBuf>;

    /// Opens a native single-file Save dialog with the provided filters.
    fn save_sqlite_file(&self, filters: &[FileFilter]) -> Option<PathBuf>;

    /// Displays a native OS error alert with the given message.
    fn show_error(&self, message: &str);

    /// Displays a native OS informational dialog with the given message.
    fn show_info(&self, message: &str);

    /// Opens the native OS print dialog for the paginated report.
    fn print_report(&self, report: &PaginatedReport) -> Result<PrintOutcome, String>;
}

/// Production dialog adapter backed by `rfd` and native print backends.
#[derive(Debug, Default)]
pub struct NativeDialogs;

impl SystemDialogs for NativeDialogs {
    fn open_sqlite_file(&self, filters: &[FileFilter]) -> Option<PathBuf> {
        let mut dialog = rfd::FileDialog::new();
        for filter in filters {
            let exts: Vec<&str> = filter.extensions.iter().map(String::as_str).collect();
            dialog = dialog.add_filter(&filter.name, &exts);
        }
        dialog.pick_file()
    }

    fn save_sqlite_file(&self, filters: &[FileFilter]) -> Option<PathBuf> {
        let mut dialog = rfd::FileDialog::new();
        for filter in filters {
            let exts: Vec<&str> = filter.extensions.iter().map(String::as_str).collect();
            dialog = dialog.add_filter(&filter.name, &exts);
        }
        dialog.save_file()
    }

    fn show_error(&self, message: &str) {
        rfd::MessageDialog::new()
            .set_title("Car Show Register")
            .set_description(message)
            .set_level(rfd::MessageLevel::Error)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }

    fn show_info(&self, message: &str) {
        rfd::MessageDialog::new()
            .set_title("Car Show Register")
            .set_description(message)
            .set_level(rfd::MessageLevel::Info)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }

    fn print_report(&self, report: &PaginatedReport) -> Result<PrintOutcome, String> {
        print_report_native(report)
    }
}
