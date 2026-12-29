use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the native print dialog shall have been invoked with {count:usize} windshield cards")]
fn cards_print_called(app: &AppWorld, count: usize) {
    let printed = app.dialogs.printed_cards.borrow();
    assert_eq!(
        printed.len(),
        1,
        "expected 1 windshield card print invocation, got {}",
        printed.len()
    );
    assert_eq!(
        printed[0].cards.len(),
        count,
        "expected {count} windshield cards, got {}",
        printed[0].cards.len()
    );
}
