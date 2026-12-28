use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[then("the People table row IDs shall be \"{expected}\"")]
fn people_order_ids(app: &AppWorld, expected: String) {
    let model = app.window().get_people_rows();
    let actual: Vec<String> = (0..model.row_count())
        .map(|i| model.row_data(i).expect("row").id.to_string())
        .collect();
    let actual_csv = actual.join(",");
    assert_eq!(
        actual_csv, expected,
        "expected People row IDs '{expected}', got '{actual_csv}'"
    );
}
