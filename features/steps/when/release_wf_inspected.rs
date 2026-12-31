use rstest_bdd_macros::when;

use crate::steps::workflow_helper::load_release_workflow;
use crate::steps::world::RepoInfraWorld;

#[when("the release workflow configuration is inspected")]
fn release_wf_inspected(world: &mut RepoInfraWorld) {
    world.release_workflow = Some(load_release_workflow());
}
