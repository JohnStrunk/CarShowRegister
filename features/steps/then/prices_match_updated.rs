use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the persisted show unit prices shall match the updated values")]
fn prices_match_updated(app: &mut AppWorld) {
    assert_eq!(
        app.observed_prices.as_ref().expect("observed_prices"),
        app.expected_prices.as_ref().expect("expected_prices")
    );
}
