use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the error modal is shown with \"{count:usize}\" error lines")]
fn err_modal_shown(app: &mut AppWorld, count: usize) {
    let lines: Vec<String> = (1..=count)
        .map(|i| {
            format!(
                "Row {i}: Invalid value in vehicle registration CSV import for testing scroll bounds."
            )
        })
        .collect();
    let window = app.window();
    window.set_error_modal_title("Import Error".into());
    window.set_error_modal_message(lines.join("\n").into());
    window.set_error_modal_visible(true);
}
