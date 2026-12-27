use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the file contents shall be unchanged")]
fn file_unchanged(app: &AppWorld) {
    let path = app
        .existing_file
        .as_ref()
        .expect("existing file path must be seeded");
    let before = app
        .existing_bytes
        .as_ref()
        .expect("initial file bytes must be recorded");
    let after = std::fs::read(path).expect("failed to read file bytes after operation");
    assert_eq!(&after, before, "expected file contents to remain unchanged");
}
