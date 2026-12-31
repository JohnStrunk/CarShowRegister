use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("no CSV export file shall be created")]
fn csv_no_file(app: &AppWorld) {
    let dir = app
        .temp_dir
        .as_ref()
        .expect("temp_dir must be initialized")
        .path();
    let csv_files: Vec<_> = std::fs::read_dir(dir)
        .expect("read temp_dir")
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
        })
        .collect();
    assert!(
        csv_files.is_empty(),
        "expected no CSV files to be created, found {csv_files:?}"
    );
}
