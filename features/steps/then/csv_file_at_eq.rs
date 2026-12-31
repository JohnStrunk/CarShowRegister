use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_export_helper::assert_csv_matches_seeded;

#[then(
    "the exported vehicles CSV file at \"{name}\" shall exist and match the expected seeded output"
)]
fn csv_file_at_eq(app: &AppWorld, name: String) {
    let dir = app
        .temp_dir
        .as_ref()
        .expect("temp_dir must be initialized")
        .path();
    let target = dir.join(&name);
    assert!(
        target.is_file(),
        "expected exported CSV file at '{}' to exist",
        target.display()
    );
    assert_csv_matches_seeded(&target);
}
