use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::mergify_helper::get_default_queue_rule;
use crate::steps::world::RepoInfraWorld;

#[then("the default queue rule shall specify a batch_size of {batch_size:u64}")]
fn the_default_queue_rule_shall_specify_batch_size(world: &RepoInfraWorld, batch_size: u64) {
    let config = world
        .mergify_config
        .as_ref()
        .expect("Mergify configuration was not evaluated");
    let queue_rule = get_default_queue_rule(config);
    let actual = queue_rule.get("batch_size").and_then(Value::as_u64);
    assert_eq!(
        actual,
        Some(batch_size),
        "Expected batch_size {batch_size}, got {actual:?} in queue rule: {queue_rule:?}"
    );
}
