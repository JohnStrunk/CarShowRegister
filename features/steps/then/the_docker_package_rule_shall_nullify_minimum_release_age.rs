use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then("the docker package rule shall nullify the minimum release age")]
fn the_docker_package_rule_shall_nullify_minimum_release_age(world: &RepoInfraWorld) {
    let rule = world
        .docker_rule
        .as_ref()
        .expect("Docker package rule was not matched");
    let value = rule
        .get("minimumReleaseAge")
        .unwrap_or_else(|| panic!("Rule does not specify 'minimumReleaseAge': {rule:?}"));
    assert!(
        value.is_null(),
        "Expected minimumReleaseAge to be null, got {value:?}"
    );
}
