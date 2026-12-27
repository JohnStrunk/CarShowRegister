use rstest_bdd_macros::given;

use crate::steps::world::RepoInfraWorld;

#[given("a configured lint check job completes with conclusion \"failure\"")]
fn a_configured_lint_check_job_completes_with_conclusion_failure(world: &mut RepoInfraWorld) {
    world
        .job_results
        .insert("lint-markdown".to_string(), "failure".to_string());
}
