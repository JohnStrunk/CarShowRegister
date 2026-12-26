from behave import when
from features.steps.workflow_helper import find_successful_ci_job, load_ci_workflow


@when(u'the CI workflow executes the path length linter')
def step_impl(context):
    workflow = load_ci_workflow()
    jobs = workflow.get("jobs", {})
    found_job_id = None
    for job_id, job in jobs.items():
        if isinstance(job, dict) and "scripts/check-path-lengths.py" in str(job):
            found_job_id = job_id
            break
    assert found_job_id is not None, (
        "No CI workflow job invokes scripts/check-path-lengths.py; "
        f"found jobs: {list(jobs.keys())}"
    )
    _, gate_job = find_successful_ci_job(workflow)
    needs = gate_job.get("needs", [])
    if isinstance(needs, str):
        needs = [needs]
    context.path_length_job_id = found_job_id
    context.path_length_in_gate = found_job_id in needs
    context.path_length_gate_needs = needs
