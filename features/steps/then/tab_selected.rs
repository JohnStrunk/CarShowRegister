use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the selected tab shall be \"{label}\" at index {index:i32}")]
fn tab_selected(app: &AppWorld, label: String, index: i32) {
    let window = app.window();
    assert_eq!(
        window.get_active_tab_index(),
        index,
        "expected active tab index {index}, got {}",
        window.get_active_tab_index()
    );
    assert_eq!(
        window.get_active_tab_label().as_str(),
        label,
        "expected active tab label '{label}', got '{}'",
        window.get_active_tab_label()
    );
}
