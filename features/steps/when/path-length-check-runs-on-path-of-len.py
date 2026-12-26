import pathlib
import subprocess
import sys
import tempfile

from behave import when
from features.steps.workflow_helper import get_repo_root


def _build_relative_path(length: int) -> str:
    prefix = "dir/"
    suffix = ".txt"
    remaining = length - len(prefix) - len(suffix)
    assert remaining > 0, f"Requested length {length} is too short for fixture path"
    rel_path = f"{prefix}{'a' * remaining}{suffix}"
    assert len(rel_path) == length, f"Expected length {length}, got {len(rel_path)}"
    return rel_path


@when(u'the path length checker runs on a temporary repository containing a {length:d}-character pathname')
@when(u'the path length checker runs on a temporary repository containing a {length:d}-character pathname{extra}')
def step_impl(context, length, extra=""):
    script_path = get_repo_root() / "scripts" / "check-path-lengths.py"
    assert script_path.exists(), f"Path length checker script not found at {script_path}"
    rel_path = _build_relative_path(length)
    with tempfile.TemporaryDirectory() as tmp_dir:
        tmp_root = pathlib.Path(tmp_dir)
        target = tmp_root / rel_path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text("fixture\n", encoding="utf-8")
        if ".git" in extra:
            git_file = tmp_root / ".git" / "objects" / ("b" * 140)
            git_file.parent.mkdir(parents=True, exist_ok=True)
            git_file.write_text("ignored\n", encoding="utf-8")
        context.path_check_result = subprocess.run(
            [sys.executable, str(script_path), str(tmp_root)],
            capture_output=True,
            text=True,
            check=False,
        )
        context.checked_offending_path = rel_path
