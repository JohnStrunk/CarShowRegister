use rstest_bdd_macros::given;

use crate::steps::world::RepoInfraWorld;

#[given("a pull request targeting \"main\" is opened or updated")]
fn a_pull_request_targeting_main_is_opened_or_updated(world: &mut RepoInfraWorld) {
    world.event_type = Some("pull_request".to_string());
    world.target_branch = Some("main".to_string());
}
