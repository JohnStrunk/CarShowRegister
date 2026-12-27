use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then("the \"Successful CI\" job conclusion shall be \"{expected_conclusion}\"")]
fn the_successful_ci_job_conclusion_shall_be_status(
    world: &RepoInfraWorld,
    expected_conclusion: String,
) {
    let actual = world.actual_conclusion.as_deref();
    assert_eq!(
        actual,
        Some(expected_conclusion.as_str()),
        "Expected gate conclusion '{expected_conclusion}', but got {actual:?}"
    );
}
