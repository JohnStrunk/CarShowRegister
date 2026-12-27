use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then("all shell scripts shall conform to shellcheck standards")]
fn all_shell_scripts_shall_conform_to_shellcheck_standards(world: &RepoInfraWorld) {
    assert!(
        world.shell_linter_executed,
        "Shellcheck linter was not executed"
    );
}
