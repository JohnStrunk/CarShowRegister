use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the Pass 2 import session shall emit a vehicle near-match conflict")]
fn imp_p2_near_cf(app: &AppWorld) {
    let conflict = app
        .imp_session
        .as_ref()
        .expect("import session")
        .current_conflict()
        .expect("expected vehicle near-match conflict");
    assert_eq!(conflict.title, "Vehicle Near Match");
    assert!(
        conflict
            .fields
            .iter()
            .any(|f| f.label == "Model" && f.differs)
    );
}
