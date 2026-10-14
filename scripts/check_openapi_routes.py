#!/usr/bin/env python3
"""Fail if Axum `.route` registrations drift from server/openapi.yaml (TASK-086).

Exit 0 when the deployed REST path+method set equals the OpenAPI paths map.
Exit 1 on missing/extra routes or unreadable inputs.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
API_DIR = ROOT / "server" / "src" / "api"
OPENAPI = ROOT / "server" / "openapi.yaml"

ROUTE_RE = re.compile(
    r"""\.route\(\s*"(?P<path>[^"]+)"\s*,\s*(?P<method>get|post|put|delete|patch)\s*\(""",
    re.MULTILINE,
)

# Minimal YAML path/method scrape (no PyYAML dependency).
PATH_KEY_RE = re.compile(r"^  (?P<path>/[^:]+):\s*$")
METHOD_RE = re.compile(r"^    (?P<method>get|post|put|delete|patch|options|head):\s*$")


def rust_routes() -> set[tuple[str, str]]:
    found: set[tuple[str, str]] = set()
    if not API_DIR.is_dir():
        return found
    for path in sorted(API_DIR.rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        for m in ROUTE_RE.finditer(text):
            found.add((m.group("method").lower(), m.group("path")))
    return found


def openapi_routes() -> set[tuple[str, str]]:
    if not OPENAPI.is_file():
        raise FileNotFoundError(str(OPENAPI))
    found: set[tuple[str, str]] = set()
    current_path: str | None = None
    in_paths = False
    for line in OPENAPI.read_text(encoding="utf-8").splitlines():
        if line.startswith("paths:"):
            in_paths = True
            current_path = None
            continue
        if in_paths and line.startswith("components:"):
            break
        if not in_paths:
            continue
        pk = PATH_KEY_RE.match(line)
        if pk:
            current_path = pk.group("path")
            continue
        if current_path is None:
            continue
        mm = METHOD_RE.match(line)
        if mm:
            found.add((mm.group("method").lower(), current_path))
    return found


def main() -> int:
    try:
        spec = openapi_routes()
    except FileNotFoundError as e:
        print(f"check_openapi_routes: missing OpenAPI file: {e}", file=sys.stderr)
        return 1
    code = rust_routes()
    if not code:
        print("check_openapi_routes: no Axum .route() entries under server/src/api/", file=sys.stderr)
        return 1
    missing_in_spec = sorted(code - spec)
    extra_in_spec = sorted(spec - code)
    if missing_in_spec or extra_in_spec:
        print("check_openapi_routes: REST inventory drift (TASK-086)", file=sys.stderr)
        for method, path in missing_in_spec:
            print(f"  missing in openapi.yaml: {method.upper()} {path}", file=sys.stderr)
        for method, path in extra_in_spec:
            print(f"  extra in openapi.yaml:   {method.upper()} {path}", file=sys.stderr)
        return 1
    print(f"check_openapi_routes: OK ({len(code)} operations match {OPENAPI.relative_to(ROOT)})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
