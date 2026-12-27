use regex::Regex;
use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then("all referenced GitHub Actions shall specify full semantic versions")]
fn all_referenced_github_actions_shall_specify_full_semantic_versions(world: &RepoInfraWorld) {
    assert!(
        !world.workflow_actions.is_empty(),
        "No workflow actions to verify"
    );

    let semver_pattern =
        Regex::new(r"^v?[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$")
            .expect("valid semver regex");
    let sha_pattern = Regex::new(r"^[0-9a-fA-F]{40}$").expect("valid sha regex");

    let mut failures = Vec::new();
    for action in &world.workflow_actions {
        let file_loc = format!("{}:{}", action.file, action.line);
        let (_, reference) = action.action_ref.split_once('@').unwrap_or_else(|| {
            panic!(
                "Action reference '{}' at {file_loc} missing '@' separator",
                action.action_ref
            )
        });

        if sha_pattern.is_match(reference) {
            if action.comment.is_empty() {
                failures.push(format!(
                    "{file_loc}: digest '{}' missing version comment (# vX.Y.Z)",
                    &reference[..7]
                ));
            } else if !semver_pattern.is_match(&action.comment) {
                failures.push(format!(
                    "{file_loc}: digest comment '{}' is not a full semantic version vX.Y.Z",
                    action.comment
                ));
            }
        } else if !semver_pattern.is_match(reference) {
            failures.push(format!(
                "{file_loc}: action version ref '{reference}' is not a full semantic version vX.Y.Z"
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "The following GitHub Actions are not specified via full vX.Y.Z:\n{}",
        failures.join("\n")
    );
}
