use rstest_bdd_macros::when;
use serde_json::Value;

use crate::steps::workflow_helper::{
    find_job_running_tool, get_repo_root, load_ci_workflow, load_yaml_mapping,
};
use crate::steps::world::RepoInfraWorld;

#[when("the CI workflow executes the YAML and workflow linter")]
fn the_ci_workflow_executes_the_yaml_and_workflow_linter(world: &mut RepoInfraWorld) {
    let workflow = load_ci_workflow();
    find_job_running_tool(&workflow, "actionlint");
    let yamllint_job_id = find_job_running_tool(&workflow, "yamllint");
    let zizmor_job_id = find_job_running_tool(&workflow, "zizmor");

    let yamllint_step = workflow
        .get("jobs")
        .and_then(|jobs| jobs.get(&yamllint_job_id))
        .and_then(|job| job.get("steps"))
        .and_then(Value::as_array)
        .and_then(|steps| {
            steps.iter().find(|step| {
                step.get("run")
                    .and_then(Value::as_str)
                    .is_some_and(|r| r.contains("yamllint"))
            })
        })
        .expect("CI yamllint step must execute yamllint via 'run'");

    let yamllint_run = yamllint_step
        .get("run")
        .and_then(Value::as_str)
        .expect("CI yamllint step must define a 'run' string");

    assert!(
        yamllint_run
            .split_whitespace()
            .any(|token| token == "--strict" || token == "-s"),
        "CI yamllint step must pass '--strict' (or '-s'), got: {yamllint_run:?}"
    );

    let yamllint_config = load_yaml_mapping(
        &get_repo_root().join(".yamllint.yaml"),
        "yamllint configuration",
    );
    let rules = yamllint_config
        .get("rules")
        .and_then(Value::as_object)
        .expect(".yamllint.yaml must define a 'rules' mapping");

    for (rule_name, rule_config) in rules {
        let level = rule_config.get("level").and_then(Value::as_str);
        assert_ne!(
            level,
            Some("warning"),
            ".yamllint.yaml rule '{rule_name}' must not use 'level: warning'"
        );
    }

    for required_error_rule in ["comments", "comments-indentation", "line-length", "truthy"] {
        let level = rules
            .get(required_error_rule)
            .and_then(|cfg| cfg.get("level"))
            .and_then(Value::as_str);
        assert_eq!(
            level,
            Some("error"),
            ".yamllint.yaml rule '{required_error_rule}' must set 'level: error'"
        );
    }

    let zizmor_step = workflow
        .get("jobs")
        .and_then(|jobs| jobs.get(&zizmor_job_id))
        .and_then(|job| job.get("steps"))
        .and_then(Value::as_array)
        .and_then(|steps| {
            steps.iter().find(|step| {
                step.get("uses")
                    .and_then(Value::as_str)
                    .is_some_and(|u| u.starts_with("zizmorcore/zizmor-action@"))
            })
        })
        .expect("CI zizmor step must use zizmorcore/zizmor-action@");

    let with_map = zizmor_step
        .get("with")
        .and_then(Value::as_object)
        .expect("CI zizmor step must define a 'with' mapping");

    assert_eq!(
        with_map.get("advanced-security").and_then(Value::as_bool),
        Some(false),
        "CI zizmor step must set 'with.advanced-security' to false"
    );
    assert_eq!(
        with_map.get("strict-collection").and_then(Value::as_bool),
        Some(true),
        "CI zizmor step must set 'with.strict-collection' to true"
    );

    world.yaml_linter_executed = true;
}
