use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("application exit shall not have been requested")]
fn exit_not_req(app: &AppWorld) {
    assert!(
        !app.exit_requested.get(),
        "expected application exit not to have been requested"
    );
}
