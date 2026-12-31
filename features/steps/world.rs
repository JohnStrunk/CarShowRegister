use std::collections::BTreeMap;
use std::process::Output;

use serde_json::Value;

#[derive(Debug, Clone)]
pub struct WorkflowAction {
    pub file: String,
    pub line: usize,
    pub action_ref: String,
    pub comment: String,
}

#[derive(Debug, Default)]
pub struct RepoInfraWorld {
    pub event_type: Option<String>,
    pub target_branch: Option<String>,
    pub evaluated_event: Option<String>,
    pub job_results: BTreeMap<String, String>,
    pub gate_executed: bool,
    pub actual_conclusion: Option<String>,
    pub markdown_linter_executed: bool,
    pub yaml_linter_executed: bool,
    pub shell_linter_executed: bool,
    pub workflow_actions: Vec<WorkflowAction>,
    pub mergify_config: Option<Value>,
    pub renovate_config: Option<Value>,
    pub cargo_config: Option<toml::Value>,
    pub ci_workflow: Option<Value>,
    pub release_workflow: Option<Value>,
    pub docker_rule: Option<Value>,
    pub workflow_package_rule: Option<Value>,
    pub slint_package_rule: Option<Value>,
    pub path_length_job_id: Option<String>,
    pub path_length_in_gate: bool,
    pub path_length_gate_needs: Vec<String>,
    pub path_check_output: Option<Output>,
    pub checked_offending_path: Option<String>,
}
