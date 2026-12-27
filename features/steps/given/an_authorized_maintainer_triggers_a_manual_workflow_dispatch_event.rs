use rstest_bdd_macros::given;

use crate::steps::world::RepoInfraWorld;

#[given("an authorized maintainer triggers a manual workflow dispatch event")]
fn an_authorized_maintainer_triggers_a_manual_workflow_dispatch_event(world: &mut RepoInfraWorld) {
    world.event_type = Some("workflow_dispatch".to_string());
}
