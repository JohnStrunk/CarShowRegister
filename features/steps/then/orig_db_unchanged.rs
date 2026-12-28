use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::read_prices_from_path;

#[then("the original database file prices shall remain unchanged from the baseline")]
fn orig_db_unchanged(app: &AppWorld) {
    let baseline = app
        .expected_prices
        .as_ref()
        .expect("baseline prices must be seeded");
    let path = app
        .existing_file
        .as_ref()
        .expect("existing database file path must be seeded");
    let actual = read_prices_from_path(path);
    assert_eq!(
        &actual, baseline,
        "expected database file prices to remain unchanged"
    );
}
