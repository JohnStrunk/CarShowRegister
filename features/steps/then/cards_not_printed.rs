use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the native print dialog shall not have been invoked for windshield cards")]
fn cards_not_printed(app: &AppWorld) {
    let printed = app.dialogs.printed_cards.borrow();
    assert!(
        printed.is_empty(),
        "expected no windshield card print calls, got {}",
        printed.len()
    );
}
