use rstest_bdd_macros::when;

use crate::steps::workflow_helper::load_ci_workflow;
use crate::steps::world::RepoInfraWorld;

#[when("the CI workflow cross-platform build configuration is inspected")]
fn ci_build_matrix_is_inspected(world: &mut RepoInfraWorld) {
    world.ci_workflow = Some(load_ci_workflow());
}
