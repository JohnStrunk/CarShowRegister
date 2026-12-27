use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("application exit shall have been requested")]
fn exit_requested(app: &AppWorld) {
    assert!(
        app.exit_requested.get(),
        "expected application exit to be requested"
    );
}
