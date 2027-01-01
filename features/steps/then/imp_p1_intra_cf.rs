use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the Pass 1 import session shall emit an intra-CSV person conflict")]
fn imp_p1_intra_cf(app: &AppWorld) {
    let conflict = app
        .imp_session
        .as_ref()
        .expect("import session")
        .current_conflict()
        .expect("expected intra-CSV conflict");
    assert_eq!(conflict.title, "Person Conflict (Within CSV)");
    assert!(
        conflict
            .fields
            .iter()
            .any(|f| f.label == "Phone" && f.differs)
    );
}
