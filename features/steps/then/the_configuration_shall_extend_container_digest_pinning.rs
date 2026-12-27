use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("the configuration shall extend container digest pinning")]
fn the_configuration_shall_extend_container_digest_pinning(world: &RepoInfraWorld) {
    let config = world
        .renovate_config
        .as_ref()
        .expect("Renovate configuration was not evaluated");
    let extends = config
        .get("extends")
        .and_then(Value::as_array)
        .expect("Expected 'extends' array in Renovate configuration");
    let found = extends
        .iter()
        .any(|item| item.as_str() == Some("docker:pinDigests"));
    assert!(
        found,
        "Expected 'docker:pinDigests' in extends: {extends:?}"
    );
}
