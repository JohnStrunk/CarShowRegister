use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("the global minimum release age shall be \"{age}\"")]
fn the_global_minimum_release_age_shall_be_age(world: &RepoInfraWorld, age: String) {
    let config = world
        .renovate_config
        .as_ref()
        .expect("Renovate configuration was not evaluated");
    let actual = config.get("minimumReleaseAge").and_then(Value::as_str);
    assert_eq!(
        actual,
        Some(age.as_str()),
        "Expected global minimumReleaseAge '{age}', got {actual:?}"
    );
}
