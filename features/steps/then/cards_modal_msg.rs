use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the in-window error modal shall contain \"{needle}\"")]
fn cards_modal_msg(app: &AppWorld, needle: String) {
    let msg = app.window().get_error_modal_message().to_string();
    assert!(
        msg.to_lowercase().contains(&needle.to_lowercase()),
        "expected modal message containing '{needle}', got '{msg}'"
    );
}
