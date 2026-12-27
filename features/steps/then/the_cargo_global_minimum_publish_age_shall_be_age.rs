use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then("the Cargo global minimum publish age shall be \"{age}\"")]
fn the_cargo_global_minimum_publish_age_shall_be_age(world: &RepoInfraWorld, age: String) {
    let config = world
        .cargo_config
        .as_ref()
        .expect("Cargo configuration was not evaluated");
    let actual = config
        .get("registry")
        .and_then(|registry| registry.get("global-min-publish-age"))
        .and_then(toml::Value::as_str);
    assert_eq!(
        actual,
        Some(age.as_str()),
        "Expected registry.global-min-publish-age '{age}', got {actual:?}"
    );
}
