use rstest_bdd_macros::when;

use crate::steps::workflow_helper::{assert_workflow_has_trigger, load_ci_workflow};
use crate::steps::world::RepoInfraWorld;

#[when("the CI workflow event dispatcher evaluates the dispatch event")]
fn the_ci_workflow_event_dispatcher_evaluates_the_dispatch_event(world: &mut RepoInfraWorld) {
    let workflow = load_ci_workflow();
    assert_workflow_has_trigger(&workflow, "workflow_dispatch", None);
    world.evaluated_event = Some("workflow_dispatch".to_string());
}
