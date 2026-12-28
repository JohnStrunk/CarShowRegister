use rstest_bdd_macros::when;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks People row {row_idx:usize}")]
fn pf_click_row(app: &mut AppWorld, row_idx: usize) {
    let window = app.window();
    let row = window
        .get_people_rows()
        .row_data(row_idx)
        .unwrap_or_else(|| panic!("missing People row {row_idx}"));
    window.invoke_people_row_clicked(row.id);
}
