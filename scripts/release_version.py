#!/usr/bin/env python3
"""Choose a release version from commit markers and render release notes."""

import argparse
import re
import sys

VERSION = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")
TAG = re.compile(r"^v?(\d+\.\d+\.\d+)(?:-[0-9A-Za-z.-]+)?$")
MARKER = re.compile(r"(?<![\w])#(major|minor|patch)(?![\w])", re.IGNORECASE)
LEVEL = {"patch": 1, "minor": 2, "major": 3}


def parse_version(value: str) -> tuple[int, int, int]:
    match = VERSION.fullmatch(value)
    if not match:
        raise ValueError(f"invalid Cargo version: {value!r}; expected X.Y.Z")
    return tuple(map(int, match.groups()))


def next_release(current: str, latest_tag: str, messages: str) -> dict[str, str]:
    current_parts = parse_version(current)
    if latest_tag:
        match = TAG.fullmatch(latest_tag)
        if not match:
            raise ValueError(f"invalid latest release tag: {latest_tag!r}")
        tagged_parts = parse_version(match.group(1))
        if tagged_parts != current_parts:
            raise ValueError(
                f"Cargo.toml version {current} does not match latest tag {latest_tag}"
            )

    levels = [LEVEL[item.lower()] for item in MARKER.findall(messages)]
    if not levels:
        return {"should_release": "false", "version": "", "tag": "", "level": "none"}

    level = max(levels)
    major, minor, patch = current_parts
    if level == LEVEL["major"]:
        major, minor, patch = major + 1, 0, 0
        name = "major"
    elif level == LEVEL["minor"]:
        minor, patch = minor + 1, 0
        name = "minor"
    else:
        patch += 1
        name = "patch"

    version = f"{major}.{minor}.{patch}"
    return {
        "should_release": "true",
        "version": version,
        "tag": f"v{version}",
        "level": name,
    }


def release_notes(messages: str) -> str:
    lines: list[str] = []
    seen: set[str] = set()
    for line in messages.splitlines():
        cleaned = MARKER.sub("", line).strip(" \t:;,-")
        if cleaned and cleaned not in seen:
            lines.append(f"- {cleaned}")
            seen.add(cleaned)
    return "\n".join(lines) or "- Fixes and improvements"


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--current-version", required=True)
    parser.add_argument("--latest-tag", default="")
    parser.add_argument("--notes-path", required=True)
    parser.add_argument("--github-output", required=True)
    args = parser.parse_args()
    messages = sys.stdin.read()
    try:
        decision = next_release(args.current_version, args.latest_tag, messages)
    except ValueError as error:
        print(error, file=sys.stderr)
        return 2
    if decision["should_release"] == "true":
        with open(args.notes_path, "w", encoding="utf-8") as notes:
            notes.write(release_notes(messages) + "\n")
    with open(args.github_output, "a", encoding="utf-8") as output:
        for key, value in decision.items():
            output.write(f"{key}={value}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
