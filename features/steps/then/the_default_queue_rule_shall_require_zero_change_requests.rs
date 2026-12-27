use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::mergify_helper::get_default_queue_rule;
use crate::steps::world::RepoInfraWorld;

#[then("the default queue rule shall require zero change requests")]
fn the_default_queue_rule_shall_require_zero_change_requests(world: &RepoInfraWorld) {
    let config = world
        .mergify_config
        .as_ref()
        .expect("Mergify configuration was not evaluated");
    let queue_rule = get_default_queue_rule(config);
    let conditions = queue_rule
        .get("queue_conditions")
        .and_then(Value::as_array)
        .expect("Expected 'queue_conditions' array in default queue rule");
    let found = conditions
        .iter()
        .filter_map(Value::as_str)
        .any(|cond| cond.contains("#changes-requested-reviews-by=0"));
    assert!(
        found,
        "Expected '#changes-requested-reviews-by=0' in queue_conditions: {conditions:?}"
    );
}
