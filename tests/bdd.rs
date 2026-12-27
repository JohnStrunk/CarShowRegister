#[path = "../features/steps/mod.rs"]
mod steps;

use rstest::fixture;
use rstest_bdd_macros::scenarios;
use steps::world::RepoInfraWorld;

#[fixture]
fn world() -> RepoInfraWorld {
    RepoInfraWorld::default()
}

scenarios!(
    "features/repo-infrastructure",
    fixtures = [world: RepoInfraWorld]
);
