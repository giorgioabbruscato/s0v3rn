#!/usr/bin/env python3
"""Enforce living documentation for features, tasks, crates, and CHANGELOG.

Exit 0 if there is nothing to check yet, or if documentation is complete.
Exit 1 when required headings, links, or crate coverage are missing.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

FEATURE_HEADINGS = [
    "## Problem / User Value",
    "## Behavior",
    "## Architecture",
    "## Public APIs / UI Surfaces",
    "## Security and Privacy",
    "## Configuration, Limits, and TTLs",
    "## Testing",
    "## Related Documents",
    "## How to Operate / Debug",
]

TASK_HEADINGS = [
    "## Goal",
    "## Acceptance Criteria",
    "## Scope",
    "## Files and Crates",
    "## Implementation Notes",
    "## Test Plan",
    "## Documentation Updates",
    "## Definition of Done",
]

FEATURE_NAME_RE = re.compile(r"^FEAT-\d{3}-.+\.md$")
TASK_NAME_RE = re.compile(r"^TASK-\d{3}-.+\.md$")
FEAT_ID_RE = re.compile(r"FEAT-\d{3}")
TASK_ID_RE = re.compile(r"TASK-\d{3}")
ADR_ID_RE = re.compile(r"ADR-\d{3}")
CHANGELOG_ITEM_RE = re.compile(r"^\s*-\s+\S")
HEADER_RE = re.compile(r"^## \[Unreleased\]\s*$", re.MULTILINE)
NEXT_HEADER_RE = re.compile(r"^## \[", re.MULTILINE)


def _md_files(directory: Path) -> list[Path]:
    if not directory.is_dir():
        return []
    return sorted(
        p
        for p in directory.iterdir()
        if p.is_file() and p.suffix == ".md" and p.name != ".gitkeep"
    )


def _missing_headings(text: str, required: list[str]) -> list[str]:
    return [h for h in required if h not in text]


def _crate_dirs() -> list[str]:
    names: list[str] = []
    crates = ROOT / "crates"
    if crates.is_dir():
        for child in sorted(crates.iterdir()):
            if child.is_dir() and (child / "Cargo.toml").exists():
                names.append(child.name)
    server = ROOT / "server"
    if (server / "Cargo.toml").exists():
        names.append("server")
    return names


def _unreleased_items(changelog: Path) -> list[str]:
    text = changelog.read_text(encoding="utf-8")
    start = HEADER_RE.search(text)
    if not start:
        return []
    rest = text[start.end() :]
    nxt = NEXT_HEADER_RE.search(rest)
    block = rest[: nxt.start()] if nxt else rest
    items: list[str] = []
    for line in block.splitlines():
        if not CHANGELOG_ITEM_RE.match(line):
            continue
        stripped = line.strip()
        if stripped in {"-", "- "}:
            continue
        if re.match(r"^-\s*$", stripped):
            continue
        # Placeholder bullets in the template (empty after dash+space only)
        if re.match(r"^-\s+$", line):
            continue
        items.append(stripped)
    return items


def check_named_docs(errors: list[str]) -> tuple[list[Path], list[Path]]:
    features = _md_files(ROOT / "_config" / "features")
    tasks = _md_files(ROOT / "_config" / "tasks")

    for path in features:
        if not FEATURE_NAME_RE.match(path.name):
            errors.append(
                f"{path.relative_to(ROOT)}: name must match FEAT-XXX-<slug>.md"
            )
        text = path.read_text(encoding="utf-8")
        missing = _missing_headings(text, FEATURE_HEADINGS)
        if missing:
            errors.append(
                f"{path.relative_to(ROOT)}: missing headings: {', '.join(missing)}"
            )

    for path in tasks:
        if not TASK_NAME_RE.match(path.name):
            errors.append(
                f"{path.relative_to(ROOT)}: name must match TASK-XXX-<slug>.md"
            )
        text = path.read_text(encoding="utf-8")
        missing = _missing_headings(text, TASK_HEADINGS)
        if missing:
            errors.append(
                f"{path.relative_to(ROOT)}: missing headings: {', '.join(missing)}"
            )
        if not FEAT_ID_RE.search(text):
            errors.append(
                f"{path.relative_to(ROOT)}: task must reference a FEAT-XXX feature"
            )

    task_texts = [p.read_text(encoding="utf-8") for p in tasks]
    feature_texts = {p: p.read_text(encoding="utf-8") for p in features}

    referenced_from_tasks: set[str] = set()
    for text in task_texts:
        referenced_from_tasks.update(FEAT_ID_RE.findall(text))

    for path, text in feature_texts.items():
        feat_id = FEAT_ID_RE.search(path.stem)
        if feat_id and feat_id.group(0) in referenced_from_tasks:
            if not TASK_ID_RE.search(text):
                errors.append(
                    f"{path.relative_to(ROOT)}: feature referenced by a task "
                    "must link back with TASK-XXX"
                )
        if (
            "_config/architecture-decisions.md" not in text
            and not ADR_ID_RE.search(text)
        ):
            errors.append(
                f"{path.relative_to(ROOT)}: feature must reference an ADR-XXX "
                "or _config/architecture-decisions.md"
            )

    return features, tasks


def check_crates_documented(errors: list[str], features: list[Path]) -> None:
    crates = _crate_dirs()
    if not crates:
        print("check_documentation: no crates/server source yet; skipping crate coverage.")
        return
    if not features:
        errors.append(
            "source crates exist but _config/features/ has no FEAT-*.md files"
        )
        return
    blob = "\n".join(p.read_text(encoding="utf-8") for p in features)
    blob += "\n".join(p.name for p in features)
    for crate in crates:
        if crate not in blob:
            errors.append(
                f"crate '{crate}' is not mentioned in any _config/features/*.md file"
            )


def check_changelog(errors: list[str]) -> None:
    changelog = ROOT / "CHANGELOG.md"
    if not changelog.exists():
        errors.append("CHANGELOG.md is missing")
        return
    items = _unreleased_items(changelog)
    for item in items:
        if not (FEAT_ID_RE.search(item) or TASK_ID_RE.search(item)):
            errors.append(
                f"CHANGELOG.md Unreleased item lacks FEAT-XXX or TASK-XXX: {item}"
            )


def main() -> int:
    errors: list[str] = []
    features_dir = ROOT / "_config" / "features"
    tasks_dir = ROOT / "_config" / "tasks"

    if not features_dir.exists() and not tasks_dir.exists() and not _crate_dirs():
        print("check_documentation: no living docs or source yet; skipping.")
        return 0

    features, _tasks = check_named_docs(errors)
    check_crates_documented(errors, features)
    check_changelog(errors)

    if errors:
        print("Documentation violations:")
        for err in errors:
            print(f"  - {err}")
        return 1
    print("check_documentation: clean")
    return 0


if __name__ == "__main__":
    sys.exit(main())
