use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::cards_helper::run_cards_pdf_proptest;

#[when("windshield card PDF layout is property-tested")]
fn cards_prop_pdf(app: &mut AppWorld) {
    app.prop_failures = run_cards_pdf_proptest();
}
