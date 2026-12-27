use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("creating the database shall succeed with a \".sqlite\" extension")]
fn create_db_sqlite_ext(app: &AppWorld) {
    let result = app
        .create_result
        .as_ref()
        .expect("create_new must have been called");
    let db = result
        .as_ref()
        .unwrap_or_else(|err| panic!("expected create_new to succeed, got {err:?}"));
    assert_eq!(
        db.path().extension().and_then(|ext| ext.to_str()),
        Some("sqlite"),
        "expected '.sqlite' extension, got {}",
        db.path().display()
    );
    assert!(
        db.path().is_file(),
        "expected created file to exist on disk"
    );
}
