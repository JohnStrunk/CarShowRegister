#!/usr/bin/env python3
"""Verify that all repository-relative file pathnames stay under 128 characters."""

from __future__ import annotations

import argparse
import os
import sys

DEFAULT_MAX_LENGTH = 127
EXCLUDED_DIRS = {".git", "__pycache__"}


def find_long_paths(root: str, max_length: int) -> tuple[int, list[tuple[int, str]]]:
    checked_count = 0
    violations: list[tuple[int, str]] = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in EXCLUDED_DIRS)
        for filename in sorted(filenames):
            full_path = os.path.join(dirpath, filename)
            rel_path = os.path.relpath(full_path, root).replace("\\", "/")
            checked_count += 1
            length = len(rel_path)
            if length > max_length:
                violations.append((length, rel_path))
    violations.sort(key=lambda item: (-item[0], item[1]))
    return checked_count, violations


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=(
            "Check that every repository-relative file pathname (excluding .git/) "
            "does not exceed the maximum allowed length."
        )
    )
    parser.add_argument(
        "root",
        nargs="?",
        default=".",
        help="Repository root directory to scan (default: current directory).",
    )
    parser.add_argument(
        "--max-length",
        type=int,
        default=DEFAULT_MAX_LENGTH,
        help=f"Maximum allowed pathname length in characters (default: {DEFAULT_MAX_LENGTH}).",
    )
    args = parser.parse_args(argv)

    root = os.path.abspath(args.root)
    if not os.path.isdir(root):
        print(f"Error: root directory does not exist: {root}", file=sys.stderr)
        return 2

    if args.max_length < 1:
        print(
            f"Error: --max-length must be at least 1, got {args.max_length}",
            file=sys.stderr,
        )
        return 2

    checked_count, violations = find_long_paths(root, args.max_length)
    if violations:
        limit_expr = f"< {args.max_length + 1}"
        for length, rel_path in violations:
            print(
                f"Path too long (actual: {length}, max: {args.max_length}, "
                f"limit: {limit_expr}): {rel_path}",
                file=sys.stderr,
            )
        print(
            f"Found {len(violations)} pathname(s) exceeding {args.max_length} characters "
            f"(limit: {limit_expr}).",
            file=sys.stderr,
        )
        return 1

    print(
        f"OK: {checked_count} file(s) checked; all pathnames are <= {args.max_length} "
        f"characters (< {args.max_length + 1})."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
