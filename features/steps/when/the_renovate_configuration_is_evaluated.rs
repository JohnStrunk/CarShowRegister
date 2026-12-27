use rstest_bdd_macros::when;

use crate::steps::renovate_helper::load_renovate_config;
use crate::steps::world::RepoInfraWorld;

#[when("the Renovate configuration is evaluated")]
fn the_renovate_configuration_is_evaluated(world: &mut RepoInfraWorld) {
    world.renovate_config = Some(load_renovate_config());
}
