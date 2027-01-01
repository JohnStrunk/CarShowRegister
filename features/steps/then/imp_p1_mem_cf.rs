use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the Pass 1 import session shall emit a person conflict on Member")]
fn imp_p1_mem_cf(app: &AppWorld) {
    let conflict = app
        .imp_session
        .as_ref()
        .expect("import session")
        .current_conflict()
        .expect("expected Member conflict");
    assert!(
        conflict
            .fields
            .iter()
            .any(|f| f.label == "Member" && f.differs),
        "expected Member field to differ: {conflict:?}"
    );
}
