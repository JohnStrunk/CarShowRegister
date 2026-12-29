mod common;

#[path = "../features/steps/mod.rs"]
mod steps;

use rstest::fixture;
use rstest_bdd_macros::scenarios;
use steps::app_world::AppWorld;
use steps::world::RepoInfraWorld;

#[fixture]
fn world() -> RepoInfraWorld {
    RepoInfraWorld::default()
}

#[fixture]
fn app() -> AppWorld {
    AppWorld::default()
}

scenarios!(
    "features/repo-infrastructure",
    fixtures = [world: RepoInfraWorld]
);

scenarios!(
    "features/desktop-ui",
    fixtures = [app: AppWorld]
);

scenarios!(
    "features/show-storage",
    fixtures = [app: AppWorld]
);

scenarios!(
    "features/registration-core",
    fixtures = [app: AppWorld]
);

scenarios!(
    "features/report-printing",
    fixtures = [app: AppWorld]
);
