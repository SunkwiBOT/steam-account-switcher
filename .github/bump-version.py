#!/usr/bin/env python3
"""Keeps the project version in sync across the files that declare it.

    python3 .github/bump-version.py --current          # version the project declares
    python3 .github/bump-version.py --check-next 0.4.2 # may it be the next release?
    python3 .github/bump-version.py --check-kit        # do the locks name a published steam-kit?
    python3 .github/bump-version.py 0.4.2              # write it everywhere

The release workflow passes the version typed when it is started by hand.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

APP_DIR = Path(__file__).resolve().parent.parent
TAURI_CONF = APP_DIR / "src-tauri" / "tauri.conf.json"
WORKSPACE_CARGO = APP_DIR / "Cargo.toml"
CARGO_LOCK = APP_DIR / "Cargo.lock"
PACKAGE_JSON = APP_DIR / "package.json"
PACKAGE_LOCK = APP_DIR / "package-lock.json"
PACKAGES = ("steam-account-switcher", "steam-core")
KIT_PACKAGE = "@sunkwi/steam-kit"


def current_version() -> str:
    return json.loads(TAURI_CONF.read_text(encoding="utf-8"))["version"]


def released_versions() -> list[str]:
    try:
        output = subprocess.run(
            ["git", "tag", "--list", "v*", "--sort=-v:refname"],
            cwd=APP_DIR,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    except (OSError, subprocess.CalledProcessError):
        return []
    return [line.strip().removeprefix("v") for line in output.splitlines() if line.strip()]


# ! A mistyped version would be published for good: only the natural follower of the last one passes.
def check_next(candidate: str) -> str | None:
    if not re.fullmatch(r"\d+\.\d+\.\d+", candidate):
        raise SystemExit(f"invalid version: {candidate!r} (expected X.Y.Z)")

    released = released_versions()
    if candidate in released:
        raise SystemExit(f"v{candidate} is already published")

    if not released:
        return None

    major, minor, patch = (int(part) for part in released[0].split("."))
    allowed = {
        f"{major}.{minor}.{patch + 1}",
        f"{major}.{minor + 1}.0",
        f"{major + 1}.0.0",
    }
    if candidate not in allowed:
        raise SystemExit(
            f"v{candidate} does not follow v{released[0]}: "
            f"expected one of {', '.join(sorted(allowed))}"
        )
    return released[0]


# ! A steam-kit that only exists on the machine that wrote the locks could not be built by anybody else.
def check_kit() -> None:
    dependency = tomllib.loads(WORKSPACE_CARGO.read_text(encoding="utf-8"))["workspace"][
        "dependencies"
    ]["steam-kit"]
    revision = dependency.get("rev", "")
    if not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise SystemExit("Cargo.toml: steam-kit needs `rev`, the full commit it is built from")

    expected = f"git+{dependency['git']}?rev={revision}#{revision}"
    sources = [
        package.get("source")
        for package in tomllib.loads(CARGO_LOCK.read_text(encoding="utf-8"))["package"]
        if package["name"] == "steam-kit"
    ]
    if sources != [expected]:
        raise SystemExit("Cargo.lock: steam-kit does not come from the commit Cargo.toml names")

    wanted = json.loads(PACKAGE_JSON.read_text(encoding="utf-8"))["dependencies"][KIT_PACKAGE]
    locked = json.loads(PACKAGE_LOCK.read_text(encoding="utf-8"))["packages"].get(
        f"node_modules/{KIT_PACKAGE}", {}
    )
    published = locked.get("resolved", "").startswith("https://registry.npmjs.org/")
    if locked.get("version") != wanted or not published or "integrity" not in locked:
        raise SystemExit(f"package-lock.json: {KIT_PACKAGE} {wanted} does not come from npm")


def write_version(version: str) -> list[str]:
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise SystemExit(f"invalid version: {version!r} (expected X.Y.Z)")

    changed: list[str] = []

    # ! Only the version line: re-serialising the file would reflow its formatting.
    conf_text = TAURI_CONF.read_text(encoding="utf-8")
    updated_conf, count = re.subn(
        r'^(\s*"version":\s*)"[^"]*"',
        rf'\1"{version}"',
        conf_text,
        count=1,
        flags=re.MULTILINE,
    )
    if count and updated_conf != conf_text:
        TAURI_CONF.write_text(updated_conf, encoding="utf-8")
        changed.append(str(TAURI_CONF.relative_to(APP_DIR)))

    cargo_text = WORKSPACE_CARGO.read_text(encoding="utf-8")
    updated_cargo, count = re.subn(
        r'(^\[workspace\.package\][\s\S]*?^version = )"[^"]*"',
        rf'\1"{version}"',
        cargo_text,
        count=1,
        flags=re.MULTILINE,
    )
    if count and updated_cargo != cargo_text:
        WORKSPACE_CARGO.write_text(updated_cargo, encoding="utf-8")
        changed.append(str(WORKSPACE_CARGO.relative_to(APP_DIR)))

    lock_text = CARGO_LOCK.read_text(encoding="utf-8")
    updated_lock = lock_text
    for package in PACKAGES:
        updated_lock = re.sub(
            rf'(name = "{re.escape(package)}"\nversion = )"[^"]*"',
            rf'\1"{version}"',
            updated_lock,
        )
    if updated_lock != lock_text:
        CARGO_LOCK.write_text(updated_lock, encoding="utf-8")
        changed.append(str(CARGO_LOCK.relative_to(APP_DIR)))

    package_text = PACKAGE_JSON.read_text(encoding="utf-8")
    updated_package, count = re.subn(
        r'^(\s*"version":\s*)"[^"]*"',
        rf'\1"{version}"',
        package_text,
        count=1,
        flags=re.MULTILINE,
    )
    if count and updated_package != package_text:
        PACKAGE_JSON.write_text(updated_package, encoding="utf-8")
        changed.append(str(PACKAGE_JSON.relative_to(APP_DIR)))

    lock_package_text = PACKAGE_LOCK.read_text(encoding="utf-8")
    updated_package_lock = re.sub(
        r'^(  "version":\s*)"[^"]*"',
        rf'\1"{version}"',
        lock_package_text,
        count=1,
        flags=re.MULTILINE,
    )
    updated_package_lock = re.sub(
        r'^(\s*"": \{\n\s*"name": "[^"]*",\n\s*"version":\s*)"[^"]*"',
        rf'\1"{version}"',
        updated_package_lock,
        count=1,
        flags=re.MULTILINE,
    )
    if updated_package_lock != lock_package_text:
        PACKAGE_LOCK.write_text(updated_package_lock, encoding="utf-8")
        changed.append(str(PACKAGE_LOCK.relative_to(APP_DIR)))

    return changed


def main() -> int:
    args = sys.argv[1:]
    if args == ["--current"]:
        print(current_version())
        return 0
    if args == ["--check-kit"]:
        check_kit()
        return 0
    if len(args) == 2 and args[0] == "--check-next":
        previous = check_next(args[1])
        check_kit()
        print(
            f"v{args[1]} follows v{previous}" if previous else f"v{args[1]} is the first release"
        )
        return 0
    if len(args) != 1:
        print(__doc__, file=sys.stderr)
        return 1

    changed = write_version(args[0])
    print(f"version {args[0]}: {', '.join(changed) if changed else 'already up to date'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
