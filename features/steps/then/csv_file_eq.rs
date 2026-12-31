use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_export_helper::assert_csv_matches_seeded;

#[then("the exported vehicles CSV file shall match the expected seeded output")]
fn csv_file_eq(app: &AppWorld) {
    let target = app
        .csv_export_target
        .as_ref()
        .expect("csv_export_target must be set");
    assert_csv_matches_seeded(target);
}
