use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the Pass 1 import session shall emit a multi-match person conflict")]
fn imp_p1_multi_cf(app: &AppWorld) {
    let conflict = app
        .imp_session
        .as_ref()
        .expect("import session")
        .current_conflict()
        .expect("expected multi-match conflict");
    assert_eq!(conflict.title, "Multiple Matching People");
    assert_eq!(conflict.candidate_count, 2);
}
