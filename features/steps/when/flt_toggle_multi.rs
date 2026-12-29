use rstest_bdd_macros::when;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[when("the organizer toggles filter multi-select option \"{value}\"")]
fn flt_toggle_multi(app: &mut AppWorld, value: String) {
    let window = app.window();
    let options = window.get_filter_multi_options();
    let idx = options
        .iter()
        .position(|opt| opt.label.as_str() == value)
        .unwrap_or_else(|| panic!("multi-select option '{value}' not found"));
    let next = !options.row_data(idx).expect("row data").selected;
    window.invoke_filter_multi_toggled(idx as i32, next);
}
