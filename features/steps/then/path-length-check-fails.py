from behave import then


@then(u'the path length check shall fail reporting length {length:d} and limit {limit:d}')
def step_impl(context, length, limit):
    result = getattr(context, "path_check_result", None)
    assert result is not None, "Path length checker was not executed"
    assert result.returncode != 0, (
        f"Expected non-zero exit code for length {length} (limit {limit}), got 0.\n"
        f"stdout: {result.stdout}"
    )
    stderr = result.stderr
    offending_path = getattr(context, "checked_offending_path", None)
    assert offending_path and offending_path in stderr, (
        f"Expected stderr to contain offending path '{offending_path}', got:\n{stderr}"
    )
    assert str(length) in stderr, (
        f"Expected stderr to contain actual length '{length}', got:\n{stderr}"
    )
    assert str(limit) in stderr, (
        f"Expected stderr to contain limit '{limit}', got:\n{stderr}"
    )
