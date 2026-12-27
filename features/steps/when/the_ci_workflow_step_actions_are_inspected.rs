use std::fs;

use regex::Regex;
use rstest_bdd_macros::when;

use crate::steps::workflow_helper::get_repo_root;
use crate::steps::world::{RepoInfraWorld, WorkflowAction};

#[when("the CI workflow step actions are inspected")]
fn the_ci_workflow_step_actions_are_inspected(world: &mut RepoInfraWorld) {
    let workflows_dir = get_repo_root().join(".github").join("workflows");
    assert!(
        workflows_dir.is_dir(),
        "Workflows directory not found at {}",
        workflows_dir.display()
    );

    let mut workflow_files: Vec<_> = fs::read_dir(&workflows_dir)
        .expect("Failed to read workflows directory")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            matches!(
                path.extension().and_then(|ext| ext.to_str()),
                Some("yml" | "yaml")
            )
        })
        .collect();
    workflow_files.sort();
    assert!(
        !workflow_files.is_empty(),
        "No workflow files found in {}",
        workflows_dir.display()
    );

    let uses_pattern =
        Regex::new(r"^\s*(?:-\s+.*)?uses:\s*([^\s#]+)(?:\s+#\s*(.*))?$").expect("valid regex");
    let mut actions = Vec::new();

    for wf_file in workflow_files {
        let file_name = wf_file
            .file_name()
            .expect("workflow file must have name")
            .to_string_lossy()
            .to_string();
        let content = fs::read_to_string(&wf_file)
            .unwrap_or_else(|err| panic!("Failed to read {}: {err}", wf_file.display()));
        for (idx, line) in content.lines().enumerate() {
            if let Some(captures) = uses_pattern.captures(line) {
                let action_ref = captures[1].to_string();
                if action_ref.starts_with("./") || action_ref.starts_with('/') {
                    continue;
                }
                let comment = captures
                    .get(2)
                    .map(|m| m.as_str().trim().to_string())
                    .unwrap_or_default();
                actions.push(WorkflowAction {
                    file: file_name.clone(),
                    line: idx + 1,
                    action_ref,
                    comment,
                });
            }
        }
    }

    assert!(
        !actions.is_empty(),
        "No external GitHub Actions references found across workflow files"
    );
    world.workflow_actions = actions;
}
