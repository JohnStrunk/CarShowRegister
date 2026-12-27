use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::mergify_helper::get_default_queue_rule;
use crate::steps::world::RepoInfraWorld;

#[then("the default queue rule shall specify merge_method as \"{merge_method}\"")]
fn the_default_queue_rule_shall_specify_merge_method(world: &RepoInfraWorld, merge_method: String) {
    let config = world
        .mergify_config
        .as_ref()
        .expect("Mergify configuration was not evaluated");
    let queue_rule = get_default_queue_rule(config);
    let actual = queue_rule.get("merge_method").and_then(Value::as_str);
    assert_eq!(
        actual,
        Some(merge_method.as_str()),
        "Expected merge_method '{merge_method}', got {actual:?} in queue rule: {queue_rule:?}"
    );
}
