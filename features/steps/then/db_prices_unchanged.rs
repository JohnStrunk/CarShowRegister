use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the active show database prices shall remain unchanged from the baseline")]
fn db_prices_unchanged(app: &AppWorld) {
    let baseline = app
        .expected_prices
        .as_ref()
        .expect("baseline prices must be seeded");
    let actual = app
        .controller()
        .current_show_prices()
        .expect("failed to read active database prices");
    assert_eq!(
        &actual, baseline,
        "expected active DB prices to remain unchanged from baseline"
    );
}
