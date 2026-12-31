use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

pub fn get_repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn load_yaml_mapping(path: &Path, label: &str) -> Value {
    assert!(
        path.exists(),
        "{label} file not found at {}",
        path.display()
    );
    let content = fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("Failed to read {}: {err}", path.display()));
    let value: Value = serde_saphyr::from_str(&content)
        .unwrap_or_else(|err| panic!("Failed to parse YAML {}: {err}", path.display()));
    assert!(
        value.is_object(),
        "Expected YAML mapping in {}, got {value:?}",
        path.display()
    );
    value
}

pub fn load_ci_workflow() -> Value {
    let workflow_path = get_repo_root()
        .join(".github")
        .join("workflows")
        .join("ci.yml");
    load_yaml_mapping(&workflow_path, "CI workflow")
}

pub fn load_release_workflow() -> Value {
    let workflow_path = get_repo_root()
        .join(".github")
        .join("workflows")
        .join("release.yml");
    load_yaml_mapping(&workflow_path, "Release workflow")
}

pub fn get_workflow_triggers(workflow: &Value) -> Option<&Value> {
    workflow.get("on").or_else(|| workflow.get("true"))
}

pub fn find_successful_ci_job(workflow: &Value) -> (String, Value) {
    let jobs = workflow
        .get("jobs")
        .and_then(Value::as_object)
        .expect("CI workflow must define a 'jobs' mapping");
    for (job_id, job) in jobs {
        let name_matches = job
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(|name| name == "Successful CI");
        if name_matches || job_id == "successful-ci" {
            return (job_id.clone(), job.clone());
        }
    }
    panic!("No job named 'Successful CI' found in CI workflow");
}

pub fn job_needs(job: &Value) -> Vec<String> {
    match job.get("needs") {
        Some(Value::String(single)) => vec![single.clone()],
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

pub fn assert_workflow_has_trigger(workflow: &Value, event: &str, target_branch: Option<&str>) {
    let triggers = get_workflow_triggers(workflow);
    match triggers {
        Some(Value::Object(map)) => {
            let config = map.get(event).unwrap_or_else(|| {
                panic!("CI workflow does not configure '{event}' trigger: {triggers:?}")
            });
            if let Some(branch) = target_branch {
                let branches = config
                    .get("branches")
                    .and_then(Value::as_array)
                    .unwrap_or_else(|| {
                        panic!("Trigger '{event}' must declare 'branches' list: {config:?}")
                    });
                assert!(
                    branches.iter().any(|b| b.as_str() == Some(branch)),
                    "Trigger '{event}' branches {branches:?} does not include '{branch}'"
                );
            }
        }
        Some(Value::Array(items)) => {
            assert!(
                items.iter().any(|item| item.as_str() == Some(event)),
                "CI workflow does not configure '{event}' trigger: {triggers:?}"
            );
            assert!(
                target_branch.is_none(),
                "Trigger '{event}' is a bare list without branch filter for {target_branch:?}"
            );
        }
        _ => panic!("CI workflow does not configure '{event}' trigger: {triggers:?}"),
    }
}

fn step_runs_or_uses(step: &Value, tool: &str) -> bool {
    let needle = tool.to_lowercase();
    let uses_match = step
        .get("uses")
        .and_then(Value::as_str)
        .is_some_and(|u| u.to_lowercase().contains(&needle));
    let run_match = step
        .get("run")
        .and_then(Value::as_str)
        .is_some_and(|r| r.to_lowercase().contains(&needle));
    uses_match || run_match
}

pub fn find_job_running_tool(workflow: &Value, tool: &str) -> String {
    let jobs = workflow
        .get("jobs")
        .and_then(Value::as_object)
        .expect("CI workflow must define a 'jobs' mapping");
    for (job_id, job) in jobs {
        let Some(steps) = job.get("steps").and_then(Value::as_array) else {
            continue;
        };
        let has_checkout = steps.iter().any(|step| {
            step.get("uses")
                .and_then(Value::as_str)
                .is_some_and(|u| u.starts_with("actions/checkout@"))
        });
        let Some(matching_step) = steps.iter().find(|step| step_runs_or_uses(step, tool)) else {
            continue;
        };
        assert!(
            has_checkout,
            "Job '{job_id}' runs '{tool}' without actions/checkout"
        );
        let disabled = matching_step
            .get("if")
            .and_then(Value::as_str)
            .is_some_and(|cond| cond.trim() == "false");
        assert!(!disabled, "Job '{job_id}' disables '{tool}' with if: false");
        let continues = matching_step
            .get("continue-on-error")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        assert!(
            !continues,
            "Job '{job_id}' sets continue-on-error: true on '{tool}'"
        );
        return job_id.clone();
    }
    let names: Vec<&str> = jobs.keys().map(String::as_str).collect();
    panic!("No CI workflow job executes '{tool}' in steps[*].run/uses; found jobs: {names:?}");
}

pub fn evaluate_gate_conclusion(prereq_results: &BTreeMap<String, String>) -> &'static str {
    if prereq_results.is_empty() {
        return "failure";
    }
    for conclusion in prereq_results.values() {
        if conclusion != "success" {
            return "failure";
        }
    }
    "success"
}
