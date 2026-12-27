use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("fees due and refund due shall match current prices and negative payments shall fail")]
fn fees_overpay_ok(app: &mut AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "fee check failures: {:?}",
        app.prop_failures
    );
    let reg = app.last_reg.as_ref().expect("last_reg must be set");
    assert_eq!(reg.fees_due_cents, 7000);
    assert_eq!(reg.person.fees_paid_cents, 10000);
    assert_eq!(reg.refund_due_cents, 3000);
}
