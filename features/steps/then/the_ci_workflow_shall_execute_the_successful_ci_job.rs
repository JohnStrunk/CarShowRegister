use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then("the CI workflow shall execute the \"Successful CI\" job")]
fn the_ci_workflow_shall_execute_the_successful_ci_job(world: &RepoInfraWorld) {
    assert!(
        world.gate_executed,
        "Expected 'Successful CI' job to be executed"
    );
}
