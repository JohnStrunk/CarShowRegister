from behave import then


@then(u'the path length check shall succeed')
def step_impl(context):
    result = getattr(context, "path_check_result", None)
    assert result is not None, "Path length checker was not executed"
    assert result.returncode == 0, (
        f"Expected exit code 0, got {result.returncode}.\n"
        f"stdout: {result.stdout}\nstderr: {result.stderr}"
    )
