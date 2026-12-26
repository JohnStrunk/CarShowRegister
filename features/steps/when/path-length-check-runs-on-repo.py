import subprocess
import sys

from behave import when
from features.steps.workflow_helper import get_repo_root


@when(u'the path length checker runs against the repository root')
def step_impl(context):
    repo_root = get_repo_root()
    script_path = repo_root / "scripts" / "check-path-lengths.py"
    assert script_path.exists(), f"Path length checker script not found at {script_path}"
    context.path_check_result = subprocess.run(
        [sys.executable, str(script_path), str(repo_root)],
        capture_output=True,
        text=True,
        check=False,
    )
    context.checked_offending_path = None
