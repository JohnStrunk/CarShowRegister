use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then("the CI workflow shall run the path length checker as a required lint job")]
fn path_length_linter_is_configured(world: &RepoInfraWorld) {
    let job_id = world
        .path_length_job_id
        .as_deref()
        .expect("Expected a CI lint job invoking check-path-lengths");
    assert!(
        world.path_length_in_gate,
        "Expected 'Successful CI' needs to include '{job_id}', got {:?}",
        world.path_length_gate_needs
    );
}
