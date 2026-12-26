from behave import then


@then(u'the CI workflow shall run the path length checker as a required lint job')
def step_impl(context):
    job_id = getattr(context, "path_length_job_id", None)
    assert job_id is not None, "Expected a CI lint job invoking scripts/check-path-lengths.py"
    assert getattr(context, "path_length_in_gate", False), (
        f"Expected 'Successful CI' needs to include '{job_id}', "
        f"got {getattr(context, 'path_length_gate_needs', [])}"
    )
