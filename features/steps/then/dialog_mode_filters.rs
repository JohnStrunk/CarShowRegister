use car_show_register::dialogs::{
    ALL_FILES_FILTER_EXTENSIONS, ALL_FILES_FILTER_NAME, DialogMode, SQLITE_FILTER_EXTENSIONS,
    SQLITE_FILTER_NAME,
};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then(
    "the file dialog shall have been opened in \"{mode}\" mode with \".sqlite\" and \"All Files\" filters"
)]
fn dialog_mode_filters(app: &AppWorld, mode: String) {
    let expected_mode = match mode.as_str() {
        "open" => DialogMode::Open,
        "save" => DialogMode::Save,
        other => panic!("unexpected dialog mode '{other}'"),
    };
    let calls = app.dialogs.calls.borrow();
    assert_eq!(
        calls.len(),
        1,
        "expected exactly 1 dialog call, got {}",
        calls.len()
    );
    let call = &calls[0];
    assert_eq!(
        call.mode, expected_mode,
        "expected dialog mode {expected_mode:?}, got {:?}",
        call.mode
    );
    assert_eq!(
        call.filters.len(),
        2,
        "expected exactly 2 filters, got {:?}",
        call.filters
    );
    assert_eq!(call.filters[0].name, SQLITE_FILTER_NAME);
    assert_eq!(
        call.filters[0].extensions,
        SQLITE_FILTER_EXTENSIONS
            .iter()
            .map(|ext| (*ext).to_string())
            .collect::<Vec<_>>(),
        "expected '.sqlite' as first filter, got {:?}",
        call.filters[0]
    );
    assert_eq!(call.filters[1].name, ALL_FILES_FILTER_NAME);
    assert_eq!(
        call.filters[1].extensions,
        ALL_FILES_FILTER_EXTENSIONS
            .iter()
            .map(|ext| (*ext).to_string())
            .collect::<Vec<_>>(),
        "expected 'All Files' (*) as second filter, got {:?}",
        call.filters[1]
    );
}
