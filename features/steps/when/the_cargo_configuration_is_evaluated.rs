use rstest_bdd_macros::when;

use crate::steps::cargo_helper::{assert_rust_toolchain_supports_cooldown, load_cargo_config};
use crate::steps::world::RepoInfraWorld;

#[when("the Cargo configuration is evaluated")]
fn the_cargo_configuration_is_evaluated(world: &mut RepoInfraWorld) {
    assert_rust_toolchain_supports_cooldown();
    world.cargo_config = Some(load_cargo_config());
}
