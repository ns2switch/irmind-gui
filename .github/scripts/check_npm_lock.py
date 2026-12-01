#!/usr/bin/env python3
"""Reject npm lockfile changes outside the explicitly reviewed inventory."""

import json
import pathlib
import sys

root = pathlib.Path(__file__).resolve().parents[2]
lock = json.loads((root / "package-lock.json").read_text(encoding="utf-8"))
manifest = json.loads((root / "package.json").read_text(encoding="utf-8"))
approved = json.loads((root / ".github/approved-npm-packages.json").read_text(encoding="utf-8"))
packages = lock["packages"]

if (root / ".npmrc").read_text(encoding="utf-8") != "ignore-scripts=true\nsave-exact=true\n":
    sys.exit("npm security settings have changed")
if manifest.get("dependencies") or manifest.get("optionalDependencies"):
    sys.exit("Runtime npm dependencies require separate approval")
if manifest.get("devDependencies") != {"typescript": "7.0.2"}:
    sys.exit("Unexpected development dependencies")
if manifest.get("scripts"):
    sys.exit("npm package scripts require review")
if packages[""].get("devDependencies") != manifest["devDependencies"]:
    sys.exit("Lockfile root does not match package.json")
if set(packages) - {""} != set(approved):
    sys.exit("npm package inventory differs from the reviewed inventory")
for name, expected in approved.items():
    actual = packages[name]
    if {key: actual.get(key) for key in expected} != expected:
        sys.exit(f"npm package metadata differs from reviewed inventory: {name}")
    if actual.get("hasInstallScript", False):
        sys.exit(f"npm installation script requires review: {name}")
    if not actual.get("dev", False):
        sys.exit(f"npm runtime package requires review: {name}")
print(f"Verified {len(approved)} reviewed npm packages")
