use rstest_bdd_macros::given;

use crate::steps::world::RepoInfraWorld;

#[given("{test_job_count:usize} test jobs have completed with conclusion \"success\"")]
fn n_test_jobs_have_completed_with_conclusion_success(
    world: &mut RepoInfraWorld,
    test_job_count: usize,
) {
    for i in 0..test_job_count {
        world
            .job_results
            .insert(format!("test_job_{i}"), "success".to_string());
    }
}
