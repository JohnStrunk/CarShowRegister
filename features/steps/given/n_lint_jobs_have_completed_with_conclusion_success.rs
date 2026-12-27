use rstest_bdd_macros::given;

use crate::steps::world::RepoInfraWorld;

#[given("{lint_job_count:usize} lint jobs have completed with conclusion \"success\"")]
fn n_lint_jobs_have_completed_with_conclusion_success(
    world: &mut RepoInfraWorld,
    lint_job_count: usize,
) {
    for i in 0..lint_job_count {
        world
            .job_results
            .insert(format!("lint_job_{i}"), "success".to_string());
    }
}
