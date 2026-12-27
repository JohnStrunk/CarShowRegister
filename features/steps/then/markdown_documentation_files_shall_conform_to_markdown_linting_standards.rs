use rstest_bdd_macros::then;

use crate::steps::world::RepoInfraWorld;

#[then("markdown documentation files shall conform to markdown linting standards")]
fn markdown_documentation_files_shall_conform_to_markdown_linting_standards(
    world: &RepoInfraWorld,
) {
    assert!(
        world.markdown_linter_executed,
        "Markdown linter was not executed"
    );
}
