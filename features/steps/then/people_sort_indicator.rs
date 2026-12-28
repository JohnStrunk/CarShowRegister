use rstest_bdd_macros::then;

use car_show_register::people_table::PeopleSortColumn;

use crate::steps::app_world::AppWorld;

#[then("the People sort indicator shall be column \"{column}\" {direction}")]
fn people_sort_indicator(app: &AppWorld, column: String, direction: String) {
    let window = app.window();
    let expected_col = PeopleSortColumn::ALL
        .into_iter()
        .find(|c| c.label() == column)
        .unwrap_or_else(|| panic!("unknown People column header '{column}'"));
    let expected_asc = match direction.as_str() {
        "ascending" => true,
        "descending" => false,
        other => panic!("unexpected sort direction '{other}'"),
    };
    assert_eq!(
        window.get_people_sort_column(),
        expected_col.index(),
        "expected sort column '{}' ({}), got {}",
        column,
        expected_col.index(),
        window.get_people_sort_column()
    );
    assert_eq!(
        window.get_people_sort_ascending(),
        expected_asc,
        "expected sort direction {direction}"
    );
}
