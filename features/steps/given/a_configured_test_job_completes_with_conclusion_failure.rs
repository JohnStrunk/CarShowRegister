use rstest_bdd_macros::given;

use crate::steps::world::RepoInfraWorld;

#[given("a configured test job completes with conclusion \"failure\"")]
fn a_configured_test_job_completes_with_conclusion_failure(world: &mut RepoInfraWorld) {
    world
        .job_results
        .insert("test".to_string(), "failure".to_string());
}
