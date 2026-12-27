use rstest_bdd_macros::then;
use serde_json::Value;

use crate::steps::world::RepoInfraWorld;

#[then("the docker package rule shall specify a weekly schedule")]
fn the_docker_package_rule_shall_specify_a_weekly_schedule(world: &RepoInfraWorld) {
    let rule = world
        .docker_rule
        .as_ref()
        .expect("Docker package rule was not matched");
    let schedules = rule
        .get("schedule")
        .and_then(Value::as_array)
        .expect("Expected 'schedule' array in docker rule");
    assert!(
        !schedules.is_empty(),
        "Expected non-empty schedule in docker rule: {rule:?}"
    );
    let schedule_str = schedules
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let days = [
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
        "week",
    ];
    assert!(
        days.iter().any(|day| schedule_str.contains(day)),
        "Schedule does not specify weekly timing: {schedules:?}"
    );
}
