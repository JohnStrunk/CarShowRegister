use rstest_bdd_macros::when;

use crate::steps::path_length_helper::run_path_length_checker;
use crate::steps::workflow_helper::get_repo_root;
use crate::steps::world::RepoInfraWorld;

#[when("the path length checker runs against the repository root")]
fn path_length_check_runs_on_repo(world: &mut RepoInfraWorld) {
    let repo_root = get_repo_root();
    world.path_check_output = Some(run_path_length_checker(&repo_root));
    world.checked_offending_path = None;
}
