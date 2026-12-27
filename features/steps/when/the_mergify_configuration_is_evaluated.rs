use rstest_bdd_macros::when;

use crate::steps::mergify_helper::load_mergify_config;
use crate::steps::world::RepoInfraWorld;

#[when("the Mergify configuration is evaluated")]
fn the_mergify_configuration_is_evaluated(world: &mut RepoInfraWorld) {
    world.mergify_config = Some(load_mergify_config());
}
