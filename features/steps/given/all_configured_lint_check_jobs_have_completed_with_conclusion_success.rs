use rstest_bdd_macros::given;

use crate::steps::world::RepoInfraWorld;

#[given("all configured lint check jobs have completed with conclusion \"success\"")]
fn all_configured_lint_check_jobs_have_completed_with_conclusion_success(
    world: &mut RepoInfraWorld,
) {
    world
        .job_results
        .insert("lint-markdown".to_string(), "success".to_string());
    world
        .job_results
        .insert("lint-yaml-and-workflows".to_string(), "success".to_string());
    world
        .job_results
        .insert("lint-shell".to_string(), "success".to_string());
    world
        .job_results
        .insert("lint-path-length".to_string(), "success".to_string());
}
