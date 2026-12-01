#!/usr/bin/env python3
"""Disposable 0.7.0 API-key provider, persistence and export-boundary check."""
import base64
import json
import os
from pathlib import Path
import queue
import shutil
import subprocess
import tempfile
import threading

REPO = Path(__file__).resolve().parents[1]
UPSTREAM = REPO / "build/qualification/learnharness-070/LearnHarness-0.7.0-x86_64.AppImage"
BINARY = REPO / "target/debug/learnharness-sync"
KEY = b"learnharness-sync-disposable-provider-key"


def main():
    if not UPSTREAM.is_file():
        raise SystemExit("Pinned disposable LearnHarness 0.7.0 image is unavailable")
    root = Path(tempfile.mkdtemp(prefix="managed-provider-", dir=REPO / "build"))
    home, data = root / "home", root / "data"
    home.mkdir(mode=0o700)
    data.mkdir(mode=0o700)
    (home / "Applications").mkdir()
    image = home / "Applications/LearnHarness-0.7.0-x86_64.AppImage"
    shutil.copy2(UPSTREAM, image)
    image.chmod(0o700)
    env = {
        "HOME": str(home), "XDG_DATA_HOME": str(data),
        "XDG_RUNTIME_DIR": os.environ["XDG_RUNTIME_DIR"],
        "WAYLAND_DISPLAY": os.environ.get("WAYLAND_DISPLAY", ""),
        "DISPLAY": os.environ.get("DISPLAY", ""),
        "XAUTHORITY": os.environ.get("XAUTHORITY", ""),
        "PATH": "/usr/bin", "LANG": "C.UTF-8",
        "HARNESS_SYNC_TEST_PROFILE": str(root / "peer-state"),
        "LEARNHARNESS_SYNC_ACCEPTANCE": "1",
        "LEARNHARNESS_SYNC_MANAGED_QA_LOG": "1",
        "LEARNHARNESS_SYNC_MANAGED_QA_ONLINE": "1",
    }
    provider_env = dict(env, LEARNHARNESS_SYNC_EXTERNAL_PROVIDER="1")
    provider = subprocess.Popen(
        ["/usr/bin/node", str(REPO / "tests/learnharness/provider.mjs")],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=provider_env)
    if provider.stdout.readline().strip() != "READY":
        raise RuntimeError("External disposable provider did not start")
    stderr = (root / "peer.stderr").open("wb")
    peer = subprocess.Popen([str(BINARY), "--managed-acceptance-peer"],
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                            stderr=stderr, text=True, bufsize=1, env=env)
    output = queue.Queue()
    threading.Thread(target=lambda: [output.put(line.rstrip("\n")) for line in peer.stdout],
                     daemon=True).start()

    def line():
        try:
            return output.get(timeout=300)
        except queue.Empty:
            raise RuntimeError("Managed provider flow timed out")

    def request(command):
        peer.stdin.write(json.dumps({"command": command, "args": {}}) + "\n")
        peer.stdin.flush()
        while True:
            value = line()
            if value.startswith("ACCEPTANCE_RESULT "):
                result = json.loads(value.removeprefix("ACCEPTANCE_RESULT "))
                if not result["ok"]:
                    raise RuntimeError(f"{command}: {result.get('error')}")
                return result.get("result")
            if value.startswith("ACCEPTANCE_ERROR"):
                raise RuntimeError(value)

    def vault(command):
        slot = data / "io.github.tenkejj.learnharness-sync/managed/slot"
        return subprocess.check_output([
            "/usr/bin/unshare", "--user", "--map-auto", "--map-root-user", "--mount",
            "/usr/bin/bwrap", "--unshare-pid", "--unshare-net", "--unshare-ipc",
            "--ro-bind", "/usr", "/usr", "--symlink", "usr/lib", "/lib64",
            "--symlink", "usr/lib", "/lib", "--proc", "/proc", "--dev", "/dev",
            "--bind", str(slot), "/slot", "/usr/bin/setpriv", "--reuid=1",
            "--regid=1", "--clear-groups", "/usr/bin/bash", "-ec",
            "cd /slot/vault-070; " + command,
        ], env=env, text=True, timeout=30).strip()

    try:
        assert line() == "ACCEPTANCE_READY"
        first = request("__qa_populate_profile")
        assert first.endswith("saved")
        first_report = json.loads(first.splitlines()[0].removeprefix("MANAGED_REAL_APP_REPORT="))
        assert first_report["messageCount"] == 4
        assert vault('gen=$(cat current); test -f "$gen/config/LearnHarness/auth.json"; '
                     'grep -Fq learnharness-sync-disposable-provider-key '
                     '"$gen/config/LearnHarness/auth.json"; echo credential-local') == "credential-local"
        second = request("__qa_extend_profile")
        assert second.endswith("saved"), second
        second_report = json.loads(second.splitlines()[0].removeprefix("MANAGED_REAL_APP_REPORT="))
        assert second_report["messageCount"] > first_report["messageCount"]
        assert vault('gen=$(cat current); grep -Fq '
                     'learnharness-sync-disposable-provider-key '
                     '"$gen/config/LearnHarness/auth.json"; echo credential-retained') == "credential-retained"
        bundle = request("__managed_capture_for_test")
        assert bundle["manifest"]["format"] == "learnharness-0.7.0-disposable-v1"
        records = bundle["records"]
        assert any(row["path"].startswith("chats/") for row in records)
        assert all(row["path"] != "settings.json" and "auth" not in row["path"] for row in records)
        assert all(KEY not in base64.b64decode(row["data"]) for row in records)
        assert KEY.decode() not in json.dumps(bundle)
        print("PASS: authenticated local provider completed a 0.7.0 conversation,")
        print("reopened with its credential, extended the transcript, and exported no key")
    finally:
        if peer.poll() is None:
            try:
                request("__shutdown")
            except Exception:
                peer.terminate()
        try:
            peer.wait(timeout=15)
        except subprocess.TimeoutExpired:
            peer.kill()
            peer.wait()
        stderr.close()
        provider.terminate()
        provider.wait(timeout=10)
        print(f"Disposable provider profile: {root}")


if __name__ == "__main__":
    main()
