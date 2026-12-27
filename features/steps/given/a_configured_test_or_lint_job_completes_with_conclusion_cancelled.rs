use rstest_bdd_macros::given;

use crate::steps::world::RepoInfraWorld;

#[given("a configured test or lint job completes with conclusion \"cancelled\"")]
fn a_configured_test_or_lint_job_completes_with_conclusion_cancelled(world: &mut RepoInfraWorld) {
    world
        .job_results
        .insert("test".to_string(), "cancelled".to_string());
}
