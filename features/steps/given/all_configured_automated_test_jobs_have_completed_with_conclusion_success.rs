use rstest_bdd_macros::given;

use crate::steps::world::RepoInfraWorld;

#[given("all configured automated test jobs have completed with conclusion \"success\"")]
fn all_configured_automated_test_jobs_have_completed_with_conclusion_success(
    world: &mut RepoInfraWorld,
) {
    world
        .job_results
        .insert("test".to_string(), "success".to_string());
}
