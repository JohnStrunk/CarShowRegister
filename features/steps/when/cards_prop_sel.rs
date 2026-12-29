use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::cards_helper::run_cards_selection_proptest;

#[when("windshield card selection and ordering are property-tested")]
fn cards_prop_sel(app: &mut AppWorld) {
    app.prop_failures = run_cards_selection_proptest();
}
