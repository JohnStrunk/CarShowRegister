use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[then("the People table shall display {count:usize} rows")]
fn people_row_count(app: &AppWorld, count: usize) {
    let actual = app.window().get_people_rows().row_count();
    assert_eq!(
        actual, count,
        "expected {count} rows in People table, got {actual}"
    );
}
