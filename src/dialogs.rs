use std::path::PathBuf;
use std::process::Command;

use crate::cards::WindshieldCardDeck;
use crate::print_backend::{PrintOutcome, print_cards_native, print_report_native};
use crate::reports::PaginatedReport;

/// GitHub Releases URL linked from the About tab.
pub const RELEASES_URL: &str = "https://github.com/JohnStrunk/CarShowRegister/releases";
/// GitHub Issues URL linked from the About tab.
pub const ISSUES_URL: &str = "https://github.com/JohnStrunk/CarShowRegister/issues";

/// Display name for the primary SQLite database file filter.
pub const SQLITE_FILTER_NAME: &str = "SQLite Databases";
/// Allowed extensions for the primary SQLite database file filter.
pub const SQLITE_FILTER_EXTENSIONS: &[&str] = &["sqlite"];
/// Display name for the CSV file filter.
pub const CSV_FILTER_NAME: &str = "CSV Files";
/// Allowed extensions for the CSV file filter.
pub const CSV_FILTER_EXTENSIONS: &[&str] = &["csv"];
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

/// Returns the standard filters for CSV save dialogs.
pub fn csv_file_filters() -> Vec<FileFilter> {
    vec![
        FileFilter {
            name: CSV_FILTER_NAME.to_string(),
            extensions: CSV_FILTER_EXTENSIONS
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

    /// Opens a native single-file Open dialog for CSV import.
    fn open_csv_file(&self, filters: &[FileFilter]) -> Option<PathBuf>;

    /// Opens a native single-file Save dialog for CSV export with a pre-filled filename.
    fn save_csv_file(&self, filters: &[FileFilter], default_file_name: &str) -> Option<PathBuf>;

    /// Displays a native OS error alert with the given message.
    fn show_error(&self, message: &str);

    /// Opens the native OS print dialog for the paginated report.
    fn print_report(&self, report: &PaginatedReport) -> Result<PrintOutcome, String>;

    /// Opens the native OS print dialog for the windshield card deck.
    fn print_cards(&self, deck: &WindshieldCardDeck) -> Result<PrintOutcome, String>;

    /// Opens an HTTPS URL in the operating system default web browser.
    fn open_url(&self, url: &str) -> Result<(), String>;
}

/// Validates that a URL uses HTTPS and contains no whitespace or control characters.
fn validate_external_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Only HTTPS URLs can be opened.".to_string());
    }
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL contains invalid whitespace or control characters.".to_string());
    }
    Ok(())
}

/// Opens an external HTTPS URL using the platform's default browser handler.
pub fn open_url_native(url: &str) -> Result<(), String> {
    validate_external_url(url)?;

    #[cfg(target_os = "windows")]
    let mut command = {
        let mut cmd = Command::new("rundll32.exe");
        cmd.args(["url.dll,FileProtocolHandler", url]);
        cmd
    };

    #[cfg(target_os = "macos")]
    let mut command = {
        let mut cmd = Command::new("open");
        cmd.arg(url);
        cmd
    };

    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = {
        let mut cmd = Command::new("xdg-open");
        cmd.arg(url);
        cmd
    };

    let status = command
        .status()
        .map_err(|err| format!("failed to launch browser command: {err}"))?;
    if !status.success() {
        return Err(format!("browser command exited with status {status}"));
    }
    Ok(())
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

    fn open_csv_file(&self, filters: &[FileFilter]) -> Option<PathBuf> {
        let mut dialog = rfd::FileDialog::new();
        for filter in filters {
            let exts: Vec<&str> = filter.extensions.iter().map(String::as_str).collect();
            dialog = dialog.add_filter(&filter.name, &exts);
        }
        dialog.pick_file()
    }

    fn save_csv_file(&self, filters: &[FileFilter], default_file_name: &str) -> Option<PathBuf> {
        let mut dialog = rfd::FileDialog::new().set_file_name(default_file_name);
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

    fn print_report(&self, report: &PaginatedReport) -> Result<PrintOutcome, String> {
        print_report_native(report)
    }

    fn print_cards(&self, deck: &WindshieldCardDeck) -> Result<PrintOutcome, String> {
        print_cards_native(deck)
    }

    fn open_url(&self, url: &str) -> Result<(), String> {
        open_url_native(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_external_url_accepts_github_urls() {
        assert!(validate_external_url(RELEASES_URL).is_ok());
        assert!(validate_external_url(ISSUES_URL).is_ok());
    }

    #[test]
    fn validate_external_url_rejects_non_https_and_invalid_chars() {
        for bad in [
            "",
            "http://github.com/JohnStrunk/CarShowRegister/releases",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https://example.com/with space",
            "https://example.com/\tbad",
            "https://example.com/\nbad",
            "https://example.com/\0bad",
        ] {
            assert!(
                validate_external_url(bad).is_err(),
                "expected validate_external_url({bad:?}) to fail"
            );
        }
    }
}
