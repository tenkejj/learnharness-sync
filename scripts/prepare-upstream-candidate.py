#!/usr/bin/env python3
"""Prepare a draft compatibility change after isolated candidate checks.

This never approves or merges a candidate. The reviewed catalog changes only
after a human reviews the draft and the managed-app qualification evidence.
"""
import argparse
import json
from pathlib import Path
import re


def version_parts(version):
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError("Invalid upstream version")
    return tuple(map(int, version.split(".")))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument("--matrix", type=Path, default=Path("support/learnharness-builds.json"))
    parser.add_argument("--body", type=Path, required=True)
    args = parser.parse_args()
    report = json.loads(args.report.read_text())
    matrix = json.loads(args.matrix.read_text())
    version = report["tag"].removeprefix("v")
    if report["tag"] != f"v{version}" or version_parts(version) <= version_parts(matrix["builds"][-1]["version"]):
        raise ValueError("Candidate must be newer than the reviewed catalog")
    if report["status"] != "candidate-schema-unchanged" or not report["schema_match"] or report["known_build"]:
        raise ValueError("Only unchanged-schema candidates can be prepared")
    asset = report["asset"]
    name = f"LearnHarness-{version}-x86_64.AppImage"
    if (asset["name"] != name or not 100_000_000 < asset["size"] < 500_000_000
            or not re.fullmatch(r"[a-f0-9]{64}", asset["sha256"])
            or asset["url"] != f"https://github.com/amosblomqvist/learnharness/releases/download/v{version}/{name}"):
        raise ValueError("Candidate asset identity is invalid")
    if report["source_sha256"] != matrix["schema_sources"]:
        raise ValueError("Reviewed source contracts changed")
    key = "v" + version.replace(".", "_")
    matrix["builds"].append({
        "version": version,
        "filename": name,
        "size": asset["size"],
        "sha256": asset["sha256"],
        "wire_format": "learnharness-0.7.0-disposable-v1",
        "vault": f"vault-{key}",
        "release_key": key,
        "source_tag": report["tag"],
    })
    args.matrix.write_text(json.dumps(matrix, indent=2) + "\n")
    args.body.write_text(
        f"Automated candidate for LearnHarness {version}. This draft does not certify the executable.\n\n"
        "Completed in the upstream monitor: official release metadata, exact AppImage length and SHA-256, "
        "unchanged tracked source contracts, isolated extraction, and strict parser regression checks.\n\n"
        "Before review and merge: inspect upstream changes beyond the tracked contracts; run the disposable "
        "managed-app session, migration and rollback checks; review security boundaries and package evidence. "
        "Keep the Sync release a prerelease while real-account or physical-device gates remain open.\n"
    )


if __name__ == "__main__":
    main()
