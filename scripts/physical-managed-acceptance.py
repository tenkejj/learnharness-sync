#!/usr/bin/env python3
"""Private two-computer acceptance using newly created disposable Btrfs profiles.

This runner never selects the caller's ordinary HOME or XDG data directory.
The feature-enabled AppImage is a private test artifact, never a release asset.
"""

import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import tempfile


MARKER = ".learnharness-sync-disposable-acceptance.json"
REGISTRY = "learnharness-builds.json"


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def regular_file(path):
    path = Path(path).absolute()
    mode = path.lstat().st_mode
    if not stat.S_ISREG(mode) or path.is_symlink():
        raise RuntimeError(f"Expected a regular, non-symlink file: {path}")
    return path


def private_root(path):
    path = Path(path).absolute()
    metadata = path.lstat()
    if not stat.S_ISDIR(metadata.st_mode) or path.is_symlink():
        raise RuntimeError("Acceptance root must be a real directory")
    if metadata.st_uid != os.getuid() or metadata.st_mode & 0o077:
        raise RuntimeError("Acceptance root must be owned by this user and mode 0700")
    return path


def verified_build(registry, version):
    registry = regular_file(registry)
    matrix = json.loads(registry.read_text(encoding="utf-8"))
    if matrix.get("matrix_version") != 1 or matrix.get("schema_profile") != "chat-v2-graph-v1-source-organization-v1-strict-text":
        raise RuntimeError("Unsupported LearnHarness compatibility registry")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise RuntimeError("Invalid explicit LearnHarness version")
    rows = [row for row in matrix.get("builds", []) if row.get("version") == version]
    if len(rows) != 1:
        raise RuntimeError(f"LearnHarness {version} has no unique verified build in the registry")
    row = rows[0]
    expected_format = ("learnharness-0.6.1-disposable-v1" if version == "0.6.1"
                       else "learnharness-0.7.0-disposable-v1")
    if (row.get("filename") != f"LearnHarness-{version}-x86_64.AppImage"
            or row.get("wire_format") != expected_format
            or not isinstance(row.get("size"), int) or not 100_000_000 < row["size"] < 500_000_000
            or not isinstance(row.get("sha256"), str)
            or not re.fullmatch(r"[a-f0-9]{64}", row["sha256"])):
        raise RuntimeError("Malformed verified LearnHarness build entry")
    return registry, row


def verify_image(path, row):
    image = regular_file(path)
    if image.stat().st_size != row["size"] or digest(image) != row["sha256"]:
        raise RuntimeError(f"LearnHarness {row['version']} image differs from the exact verified x86_64 build")
    return image


def environment(root, test=False):
    runtime = os.environ.get("XDG_RUNTIME_DIR")
    if not runtime:
        raise RuntimeError("A graphical desktop XDG_RUNTIME_DIR is required")
    env = {
        "HOME": str(root / "home"),
        "XDG_DATA_HOME": str(root / "data"),
        "XDG_RUNTIME_DIR": runtime,
        "PATH": "/usr/bin",
        "LANG": "C.UTF-8",
    }
    for key in ("DISPLAY", "WAYLAND_DISPLAY", "XAUTHORITY"):
        if os.environ.get(key):
            env[key] = os.environ[key]
    if test:
        env["LEARNHARNESS_SYNC_ACCEPTANCE"] = "1"
        env["LEARNHARNESS_SYNC_MANAGED_QA_LOG"] = "1"
    return env


def sync_directory(path):
    directory = os.open(path, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(directory)
    finally:
        os.close(directory)


def write_state(root, state):
    temporary = root / (MARKER + ".next")
    with temporary.open("x", encoding="utf-8") as target:
        os.chmod(temporary, 0o600)
        json.dump(state, target, sort_keys=True)
        target.write("\n")
        target.flush()
        os.fsync(target.fileno())
    temporary.replace(root / MARKER)
    sync_directory(root)


def read_state(root):
    root = private_root(root)
    if not root.name.startswith("learnharness-sync-physical-"):
        raise RuntimeError("Refusing a root outside the disposable acceptance naming contract")
    marker = regular_file(root / MARKER)
    state = json.loads(marker.read_text(encoding="utf-8"))
    if state.get("format") != "learnharness-sync-disposable-v1":
        raise RuntimeError("This is not a prepared disposable acceptance root")
    registry = regular_file(root / REGISTRY)
    if digest(registry) != state["registry_sha256"]:
        raise RuntimeError("Disposable compatibility registry changed")
    _, build = verified_build(registry, state["learnharness_version"])
    if build["sha256"] != state["learnharness_sha256"]:
        raise RuntimeError("Disposable LearnHarness build identity changed")
    verify_image(root / "home/Applications" / build["filename"], build)
    pinned = root / "data/io.github.tenkejj.learnharness-sync/managed/pinned-images" / f'{build["sha256"]}.AppImage'
    verify_image(pinned, build)
    if (pinned.parent.parent / "selected-version").read_text() != build["version"] + "\n":
        raise RuntimeError("Disposable managed version selection changed")
    for name in ("home", "data"):
        path = root / name
        if path.is_symlink() or not path.is_dir() or path.stat().st_uid != os.getuid():
            raise RuntimeError("Disposable acceptance directories changed")
    for name in ("ordinary", "acceptance"):
        artifact = regular_file(state[name]["path"])
        if digest(artifact) != state[name]["sha256"]:
            raise RuntimeError(f"{name} AppImage changed since preparation")
    return root, state


def prepare(args):
    parent = private_root(args.parent)
    filesystem = subprocess.check_output(
        ["/usr/bin/stat", "-f", "-c", "%T", str(parent)], text=True
    ).strip()
    if filesystem != "btrfs":
        raise RuntimeError("Prepare inside a private directory on Btrfs")
    ordinary = regular_file(args.ordinary)
    acceptance = regular_file(args.acceptance)
    registry, build = verified_build(args.registry, args.version)
    upstream = verify_image(args.learnharness, build)
    root = Path(tempfile.mkdtemp(prefix="learnharness-sync-physical-", dir=parent))
    try:
        for name in ("home", "data"):
            (root / name).mkdir(mode=0o700)
        applications = root / "home/Applications"
        applications.mkdir(mode=0o700)
        private_app = applications / build["filename"]
        with upstream.open("rb") as source, private_app.open("xb") as target:
            os.chmod(private_app, 0o700)
            for chunk in iter(lambda: source.read(1024 * 1024), b""):
                target.write(chunk)
            target.flush()
            os.fsync(target.fileno())
        verify_image(private_app, build)
        pinned_dir = root / "data/io.github.tenkejj.learnharness-sync/managed/pinned-images"
        pinned_dir.mkdir(parents=True, mode=0o700)
        pinned_dir.parent.chmod(0o700)
        pinned = pinned_dir / f'{build["sha256"]}.AppImage'
        with private_app.open("rb") as source, pinned.open("xb") as target:
            os.chmod(pinned, 0o700)
            for chunk in iter(lambda: source.read(1024 * 1024), b""):
                target.write(chunk)
            target.flush()
            os.fsync(target.fileno())
        verify_image(pinned, build)
        with (pinned_dir.parent / "selected-version").open("x") as target:
            target.write(build["version"] + "\n")
            target.flush()
            os.fsync(target.fileno())
        sync_directory(pinned_dir.parent)
        with registry.open("rb") as source, (root / REGISTRY).open("xb") as target:
            os.chmod(root / REGISTRY, 0o600)
            target.write(source.read())
            target.flush()
            os.fsync(target.fileno())
        if digest(root / REGISTRY) != digest(registry):
            raise RuntimeError("Private compatibility registry copy failed integrity check")
        ordinary_check = subprocess.run(
            [str(ordinary), "--managed-acceptance-peer"],
            env=environment(root), capture_output=True, text=True, timeout=20,
        )
        if ordinary_check.returncode != 64 or "absent from production builds" not in ordinary_check.stderr:
            raise RuntimeError("Ordinary AppImage unexpectedly contains the acceptance console")
        write_state(root, {
            "format": "learnharness-sync-disposable-v1", "state": "prepared",
            "registry_sha256": digest(registry),
            "learnharness_version": build["version"],
            "learnharness_sha256": build["sha256"],
            "ordinary": {"path": str(ordinary), "sha256": digest(ordinary)},
            "acceptance": {"path": str(acceptance), "sha256": digest(acceptance)},
        })
    except BaseException:
        # Disposable verified images may already exist before the marker.
        # Never recursively delete a root after a vault may exist.
        print(f"Preparation stopped; inspect this new disposable directory: {root}", file=sys.stderr)
        raise
    print(root)


def rebind(root, state, ordinary_path, acceptance_path):
    """Point a retained disposable root at a newly checksummed test package.

    The old package is verified by read_state before this call. Only the
    acceptance marker changes; vaults, identity, conversations, and backups
    are not opened or copied.
    """
    if state["state"] == "operation-in-progress":
        raise RuntimeError("An acceptance operation has an uncertain outcome")
    ordinary = regular_file(ordinary_path)
    acceptance = regular_file(acceptance_path)
    if ordinary == acceptance or "PRIVATE-ACCEPTANCE" in ordinary.name or "PRIVATE-ACCEPTANCE" not in acceptance.name:
        raise RuntimeError("Select distinct ordinary and PRIVATE-ACCEPTANCE AppImages")
    ordinary_check = subprocess.run(
        [str(ordinary), "--managed-acceptance-peer"],
        env=environment(root), capture_output=True, text=True, timeout=20,
    )
    if ordinary_check.returncode != 64 or "absent from production builds" not in ordinary_check.stderr:
        raise RuntimeError("New ordinary AppImage unexpectedly contains the acceptance console")
    with tempfile.TemporaryDirectory(prefix="learnharness-sync-package-probe-", dir=root.parent) as probe_dir:
        probe_root = Path(probe_dir)
        for name in ("home", "data"):
            (probe_root / name).mkdir(mode=0o700)
        acceptance_check = subprocess.run(
            [str(acceptance), "--managed-acceptance-peer"],
            input='{"command":"__shutdown","args":{}}\n',
            env=environment(probe_root, test=True),
            capture_output=True, text=True, timeout=30,
        )
        if acceptance_check.returncode != 0 or 'ACCEPTANCE_RESULT {"ok":true}' not in acceptance_check.stdout:
            raise RuntimeError("New PRIVATE-ACCEPTANCE AppImage did not pass its isolated console probe")
    updated = dict(state)
    updated["ordinary"] = {"path": str(ordinary), "sha256": digest(ordinary)}
    updated["acceptance"] = {"path": str(acceptance), "sha256": digest(acceptance)}
    if updated["ordinary"]["sha256"] == updated["acceptance"]["sha256"]:
        raise RuntimeError("Ordinary and private AppImages must differ")
    write_state(root, updated)
    print(json.dumps({"rebound": True, "root": str(root), "state": state["state"]}, sort_keys=True))


def console_request(root, state, command):
    request = json.dumps({"command": command, "args": {}}) + "\n"
    shutdown = json.dumps({"command": "__shutdown", "args": {}}) + "\n"
    result = subprocess.run(
        [state["acceptance"]["path"], "--managed-acceptance-peer"],
        input=request + shutdown, env=environment(root, test=True),
        capture_output=True, text=True, timeout=300,
    )
    responses = []
    for line in result.stdout.splitlines():
        if line.startswith("ACCEPTANCE_RESULT "):
            responses.append(json.loads(line.removeprefix("ACCEPTANCE_RESULT ")))
    if result.returncode or len(responses) < 2 or not responses[0].get("ok") or not responses[1].get("ok"):
        reason = next((row.get("error") for row in responses if not row.get("ok")), None)
        raise RuntimeError(
            f"Private acceptance operation failed (exit {result.returncode}): "
            f"{str(reason or result.stderr[-800:] or 'no result')[:800]}; "
            "disposable profile retained for inspection"
        )
    return responses[0]["result"]


def test_operation(root, state, command):
    if state["state"] not in ("prepared", "seeded", "extended"):
        raise RuntimeError("Prior acceptance operation has an uncertain outcome; inspect the disposable profile")
    if command == "__qa_populate_profile" and state["state"] != "prepared":
        raise RuntimeError("Initial test conversation may only be created once")
    state["state"] = "operation-in-progress"
    write_state(root, state)
    output = console_request(root, state, command)
    report = next(
        (line for line in output.splitlines() if line.startswith("MANAGED_REAL_APP_REPORT=")),
        None,
    )
    if not report:
        raise RuntimeError("Real LearnHarness report was absent; profile retained for inspection")
    content = json.loads(report.removeprefix("MANAGED_REAL_APP_REPORT="))
    state["state"] = "seeded" if command == "__qa_populate_profile" else "extended"
    write_state(root, state)
    print(json.dumps({
        "state": state["state"], "chatId": content["chatId"],
        "messageCount": content["messageCount"],
        "propositionCount": len(content["propositionIds"]),
        "chainCount": len(content["chainIds"]),
    }, sort_keys=True))


def verify(root, state, chat_id, expected_messages):
    if state["state"] == "operation-in-progress":
        raise RuntimeError("A previous acceptance operation has an uncertain outcome")
    bundle = console_request(root, state, "__managed_capture_for_test")
    manifest = bundle["manifest"]
    _, build = verified_build(root / REGISTRY, state["learnharness_version"])
    if manifest["format"] != build["wire_format"]:
        raise RuntimeError("Managed capture uses another LearnHarness wire format")
    files = manifest["files"]
    records = {row["path"]: base64.b64decode(row["data"], validate=True) for row in bundle["records"]}
    if len(records) != len(files) or set(records) != {row["path"] for row in files}:
        raise RuntimeError("Managed capture inventory differs from its manifest")
    for row in files:
        data = records[row["path"]]
        if len(data) != row["size"] or hashlib.sha256(data).hexdigest() != row["hash"]:
            raise RuntimeError("Managed capture content failed an independent hash check")
    chat = json.loads(records[f"chats/{chat_id}.json"])
    messages = chat["messages"]
    if chat["id"] != chat_id or len(messages) != expected_messages:
        raise RuntimeError("Conversation identity or message count differs")
    message_ids = {row["id"] for row in messages}
    nodes = [json.loads(line) for line in records["graph/nodes.jsonl"].splitlines() if line]
    chains = [json.loads(line) for line in records["graph/chains.jsonl"].splitlines() if line]
    node_ids = {row["id"] for row in nodes}
    if len(nodes) != 3 or len(chains) != 2 or len(node_ids) != 3:
        raise RuntimeError("Knowledge graph proposition or chain count differs")
    if not all(any(anchor["chatId"] == chat_id and anchor["messageId"] in message_ids
                   for anchor in row["provenance"]) for row in nodes):
        raise RuntimeError("Knowledge graph message provenance differs")
    if not all(set(chain["premises"]).issubset(node_ids) and chain["conclusion"] in node_ids
               for chain in chains):
        raise RuntimeError("Knowledge graph relationships differ")
    positions = json.loads(records["graph/positions.json"])["positions"]
    if len(positions) != 4 or not node_ids.issubset(positions) or not any(chain["id"] in positions for chain in chains):
        raise RuntimeError("Saved graph layout differs")
    if state["learnharness_version"] in ("0.7.0", "0.8.0"):
        organization = json.loads(records["graph/source-organization.json"])
        folders = organization["folders"]
        if (organization["version"] != 1 or len(folders) != 1
                or folders[0]["name"] != "Disposable 0.7 folder"
                or organization["placements"][chat_id]["folderId"] != folders[0]["id"]):
            raise RuntimeError("LearnHarness 0.7.0 conversation folder placement differs")
    print(json.dumps({
        "verified": True, "chatId": chat_id,
        "messageIds": sorted(message_ids),
        "propositionIds": sorted(node_ids),
        "chainIds": sorted(chain["id"] for chain in chains),
        "files": len(files), "bytes": sum(row["size"] for row in files),
        "revision": manifest["revision"],
    }, sort_keys=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    choices = parser.add_subparsers(dest="action", required=True)
    create = choices.add_parser("prepare", help="Create a new isolated acceptance HOME on Btrfs")
    for name in ("parent", "ordinary", "acceptance", "learnharness"):
        create.add_argument("--" + name, type=Path, required=True)
    create.add_argument("--registry", type=Path, required=True)
    create.add_argument("--version", required=True, choices=("0.6.1", "0.7.0", "0.8.0"))
    for name in ("seed", "extend", "app", "learnharness", "snapshot", "verify"):
        action = choices.add_parser(name)
        action.add_argument("root", type=Path)
        if name == "verify":
            action.add_argument("--chat-id", required=True)
            action.add_argument("--messages", type=int, required=True)
    update = choices.add_parser("rebind", help="Use a new private package with an existing disposable root")
    update.add_argument("root", type=Path)
    update.add_argument("--ordinary", type=Path, required=True)
    update.add_argument("--acceptance", type=Path, required=True)
    args = parser.parse_args()
    if args.action == "prepare":
        prepare(args)
        return
    root, state = read_state(args.root)
    if args.action == "rebind":
        rebind(root, state, args.ordinary, args.acceptance)
        return
    if args.action in ("seed", "extend"):
        test_operation(root, state, "__qa_populate_profile" if args.action == "seed" else "__qa_extend_profile")
        return
    if args.action == "verify":
        verify(root, state, args.chat_id, args.messages)
        return
    if state["state"] == "operation-in-progress":
        raise RuntimeError("A previous acceptance operation has an uncertain outcome")
    option = {"app": None, "learnharness": "--managed-launch", "snapshot": "--managed-snapshot"}[args.action]
    command = [state["ordinary"]["path"]] + ([option] if option else [])
    raise SystemExit(subprocess.run(command, env=environment(root), check=False).returncode)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, RuntimeError, subprocess.TimeoutExpired) as error:
        print(f"Acceptance refused: {error}", file=sys.stderr)
        raise SystemExit(1) from None
