use rstest_bdd_macros::when;

use car_show_register::people_table::PeopleSortColumn;

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks the People column header \"{column}\"")]
fn people_click_header(app: &mut AppWorld, column: String) {
    let col = PeopleSortColumn::ALL
        .into_iter()
        .find(|c| c.label() == column)
        .unwrap_or_else(|| panic!("unknown People column header '{column}'"));
    app.window().invoke_people_header_clicked(col.index());
}
