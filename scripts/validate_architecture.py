#!/usr/bin/env python3
"""Enforce SovereignChat crate and module boundaries.

Exit 0 if the source tree is not present yet or if the graph is clean.
Exit 1 on architectural violations.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

WORKSPACE_CRATES = {
    "sovereign-crypto",
    "sovereign-protocol",
    "sovereign-network",
    "sovereign-storage",
    "sovereign-api",
    "server",
}

ALLOWED_EDGES: dict[str, set[str]] = {
    "sovereign-crypto": set(),
    "sovereign-protocol": {"sovereign-crypto"},
    "sovereign-network": {"sovereign-crypto", "sovereign-protocol"},
    "sovereign-storage": {"sovereign-crypto"},
    "sovereign-api": {"sovereign-protocol"},
    "server": {
        "sovereign-crypto",
        "sovereign-protocol",
        "sovereign-network",
        "sovereign-storage",
        "sovereign-api",
    },
}

FORBIDDEN_DEPS_IN_CRYPTO = {
    "axum",
    "tonic",
    "tonic-build",
    "warp",
    "actix-web",
    "rocket",
    "tauri",
    "dioxus",
}

DART_FORBIDDEN = (
    "pointycastle",
    "ed25519_edwards",
    "pinenacl",
    "tweetnacl",
)

MEMBER_RE = re.compile(r'^\s*"([^"]+)"\s*,?\s*$', re.MULTILINE)
USE_SIBLING_RE = re.compile(
    r"^\s*use\s+crate::modules::([A-Za-z0-9_]+)",
    re.MULTILINE,
)


def _dep_names(cargo_text: str) -> set[str]:
    names: set[str] = set()
    lines = cargo_text.splitlines()
    in_deps = False
    for line in lines:
        stripped = line.strip()
        if stripped.startswith("[") and stripped.endswith("]"):
            in_deps = stripped in {
                "[dependencies]",
                "[dev-dependencies]",
                "[build-dependencies]",
                "[workspace.dependencies]",
            }
            continue
        if not in_deps or not stripped or stripped.startswith("#"):
            continue
        match = re.match(r"^([A-Za-z0-9_-]+)\s*=", stripped)
        if match:
            names.add(match.group(1).replace("_", "-"))
    return names


def _package_name(cargo_text: str) -> str | None:
    match = re.search(r'(?m)^name\s*=\s*"([^"]+)"', cargo_text)
    return match.group(1) if match else None


def _find_cargo_tomls() -> list[Path]:
    tomls: list[Path] = []
    root_cargo = ROOT / "Cargo.toml"
    if root_cargo.exists():
        tomls.append(root_cargo)
        text = root_cargo.read_text(encoding="utf-8")
        members_block = re.search(
            r"\[workspace\][\s\S]*?members\s*=\s*\[([\s\S]*?)\]",
            text,
        )
        if members_block:
            for member in MEMBER_RE.findall(members_block.group(1)):
                path = ROOT / member / "Cargo.toml"
                if path.exists():
                    tomls.append(path)
        for extra in (ROOT / "crates").glob("*/Cargo.toml"):
            if extra not in tomls:
                tomls.append(extra)
        server = ROOT / "server" / "Cargo.toml"
        if server.exists() and server not in tomls:
            tomls.append(server)
    else:
        tomls.extend(ROOT.glob("crates/*/Cargo.toml"))
        server = ROOT / "server" / "Cargo.toml"
        if server.exists():
            tomls.append(server)
    return tomls


def _cycle(graph: dict[str, set[str]]) -> list[str] | None:
    visiting: set[str] = set()
    visited: set[str] = set()
    stack: list[str] = []

    def dfs(node: str) -> list[str] | None:
        visiting.add(node)
        stack.append(node)
        for nxt in graph.get(node, ()):
            if nxt in visiting:
                start = stack.index(nxt)
                return stack[start:] + [nxt]
            if nxt not in visited:
                found = dfs(nxt)
                if found:
                    return found
        stack.pop()
        visiting.remove(node)
        visited.add(node)
        return None

    for key in graph:
        if key not in visited:
            found = dfs(key)
            if found:
                return found
    return None


def check_crate_graph(errors: list[str], warnings: list[str]) -> None:
    tomls = _find_cargo_tomls()
    if not tomls:
        print("validate_architecture: no Cargo.toml found; skipping crate graph.")
        return

    graph: dict[str, set[str]] = {}
    for cargo_path in tomls:
        text = cargo_path.read_text(encoding="utf-8")
        name = _package_name(text)
        if name is None:
            continue
        deps = _dep_names(text)
        workspace_deps = {d for d in deps if d in WORKSPACE_CRATES and d != name}
        graph[name] = workspace_deps

        if name in ALLOWED_EDGES:
            illegal = workspace_deps - ALLOWED_EDGES[name]
            for dep in sorted(illegal):
                errors.append(
                    f"{cargo_path}: '{name}' must not depend on '{dep}' "
                    f"(allowed: {sorted(ALLOWED_EDGES[name]) or 'none'})"
                )

        if name == "sovereign-crypto":
            bad = deps & FORBIDDEN_DEPS_IN_CRYPTO
            for dep in sorted(bad):
                errors.append(
                    f"{cargo_path}: sovereign-crypto must not depend on '{dep}'"
                )

    cycle = _cycle(graph)
    if cycle:
        errors.append("circular crate dependency: " + " -> ".join(cycle))

    if (ROOT / "core").is_dir():
        warnings.append(
            "non-canonical path 'core/' found; use crates/sovereign-* per ADRs"
        )


def check_server_modules(errors: list[str]) -> None:
    modules_root = ROOT / "server" / "src" / "modules"
    if not modules_root.is_dir():
        return
    module_names = {
        p.name for p in modules_root.iterdir() if p.is_dir() or p.suffix == ".rs"
    }
    module_names = {n[:-3] if n.endswith(".rs") else n for n in module_names}
    for rust_file in modules_root.rglob("*.rs"):
        rel = rust_file.relative_to(ROOT)
        parts = rust_file.relative_to(modules_root).parts
        owner = parts[0]
        if owner.endswith(".rs"):
            owner = owner[:-3]
        text = rust_file.read_text(encoding="utf-8")
        for sibling in USE_SIBLING_RE.findall(text):
            if sibling != owner and sibling in module_names:
                errors.append(
                    f"{rel}: module '{owner}' imports crate::modules::{sibling}; "
                    "modules must communicate via traits/events, wired in main.rs"
                )


def check_dart_crypto(errors: list[str]) -> None:
    pubspecs = list(ROOT.glob("mobile/**/pubspec.yaml"))
    pubspecs += list(ROOT.glob("**/pubspec.yaml"))
    seen = set()
    for pubspec in pubspecs:
        if pubspec in seen:
            continue
        seen.add(pubspec)
        text = pubspec.read_text(encoding="utf-8")
        for pkg in DART_FORBIDDEN:
            if re.search(rf"^\s*{re.escape(pkg)}\s*:", text, re.MULTILINE):
                errors.append(
                    f"{pubspec.relative_to(ROOT)}: Dart package '{pkg}' is forbidden; "
                    "cryptography belongs in Rust (FFI/WASM)"
                )


def main() -> int:
    errors: list[str] = []
    warnings: list[str] = []
    check_crate_graph(errors, warnings)
    check_server_modules(errors)
    check_dart_crypto(errors)

    for warning in warnings:
        print(f"WARNING: {warning}")
    if errors:
        print("Architecture violations:")
        for err in errors:
            print(f"  - {err}")
        return 1
    print("validate_architecture: clean")
    return 0


if __name__ == "__main__":
    sys.exit(main())
