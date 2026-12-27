use rstest_bdd_macros::given;

use crate::steps::world::RepoInfraWorld;

#[given("a commit is pushed directly to branch \"main\"")]
fn a_commit_is_pushed_directly_to_branch_main(world: &mut RepoInfraWorld) {
    world.event_type = Some("push".to_string());
    world.target_branch = Some("main".to_string());
}
