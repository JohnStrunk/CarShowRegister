use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then("the Cargo resolver incompatible publish age policy shall be \"{policy}\"")]
fn the_cargo_resolver_incompatible_publish_age_policy_shall_be_policy(
    world: &RepoInfraWorld,
    policy: String,
) {
    let config = world
        .cargo_config
        .as_ref()
        .expect("Cargo configuration was not evaluated");
    let actual = config
        .get("resolver")
        .and_then(|resolver| resolver.get("incompatible-publish-age"))
        .and_then(toml::Value::as_str);
    assert_eq!(
        actual,
        Some(policy.as_str()),
        "Expected resolver.incompatible-publish-age '{policy}', got {actual:?}"
    );
}
