use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::workflow_helper::get_workflow_triggers;
use crate::steps::world::RepoInfraWorld;

#[then("the release workflow shall trigger on semantic version tag pushes")]
fn release_tag_trigger(world: &RepoInfraWorld) {
    let workflow = world
        .release_workflow
        .as_ref()
        .expect("Release workflow must be loaded before asserting triggers");
    let triggers = get_workflow_triggers(workflow)
        .and_then(Value::as_object)
        .expect("Release workflow must define an 'on' mapping");
    let tags = triggers
        .get("push")
        .and_then(|push| push.get("tags"))
        .and_then(Value::as_array)
        .expect("Release workflow must define 'on.push.tags' list");
    assert!(
        tags.iter()
            .filter_map(Value::as_str)
            .any(|pattern| pattern.starts_with('v') && pattern.contains('[')),
        "Release workflow 'on.push.tags' must include a v* SemVer glob pattern; got {tags:?}"
    );
}
