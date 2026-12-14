"""The private physical runner only accepts reviewed build identities."""

import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock


ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "physical_managed_acceptance", ROOT / "scripts/physical-managed-acceptance.py"
)
RUNNER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(RUNNER)
REGISTRY = ROOT / "support/learnharness-builds.json"


class PhysicalManagedAcceptanceRegistryTests(unittest.TestCase):
    def test_both_reviewed_versions_keep_distinct_verified_images(self):
        old = RUNNER.verified_build(REGISTRY, "0.6.1")[1]
        new = RUNNER.verified_build(REGISTRY, "0.7.0")[1]
        latest = RUNNER.verified_build(REGISTRY, "0.8.0")[1]
        self.assertEqual(old["filename"], "LearnHarness-0.6.1-x86_64.AppImage")
        self.assertEqual(new["filename"], "LearnHarness-0.7.0-x86_64.AppImage")
        self.assertNotEqual(old["sha256"], new["sha256"])
        self.assertNotEqual(old["wire_format"], new["wire_format"])
        self.assertEqual(latest["wire_format"], new["wire_format"])
        self.assertNotEqual(latest["sha256"], new["sha256"])

    def test_unknown_and_malformed_builds_are_refused(self):
        with self.assertRaisesRegex(RuntimeError, "no unique verified build"):
            RUNNER.verified_build(REGISTRY, "0.9.0")
        with tempfile.TemporaryDirectory() as temporary:
            matrix = json.loads(REGISTRY.read_text())
            matrix["builds"][1]["sha256"] = "unverified"
            path = Path(temporary) / "learnharness-builds.json"
            path.write_text(json.dumps(matrix))
            with self.assertRaisesRegex(RuntimeError, "Malformed verified"):
                RUNNER.verified_build(path, "0.7.0")
            matrix["builds"][1] = matrix["builds"][0]
            path.write_text(json.dumps(matrix))
            with self.assertRaisesRegex(RuntimeError, "no unique verified build"):
                RUNNER.verified_build(path, "0.7.0")

    def test_rebind_only_updates_artifact_references_after_safe_probe(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            ordinary = root / "LearnHarness-Sync_0.2.0-alpha.1_amd64.AppImage"
            acceptance = root / "LearnHarness-Sync_0.2.0-alpha.1_PRIVATE-ACCEPTANCE.AppImage"
            ordinary.write_bytes(b"ordinary")
            acceptance.write_bytes(b"acceptance")
            original = {"state": "seeded", "learnharness_version": "0.7.0", "identity": "keep"}
            ordinary_probe = mock.Mock(returncode=64, stderr="absent from production builds")
            acceptance_probe = mock.Mock(returncode=0, stdout='ACCEPTANCE_RESULT {"ok":true}\n')
            with (mock.patch.object(RUNNER, "environment", return_value={}),
                  mock.patch.object(RUNNER.subprocess, "run", side_effect=[ordinary_probe, acceptance_probe]),
                  mock.patch.object(RUNNER, "write_state") as write):
                RUNNER.rebind(root, original, ordinary, acceptance)
            updated = write.call_args.args[1]
            self.assertEqual(updated["identity"], "keep")
            self.assertEqual(updated["learnharness_version"], "0.7.0")
            self.assertEqual(updated["ordinary"]["sha256"], RUNNER.digest(ordinary))
            self.assertEqual(updated["acceptance"]["sha256"], RUNNER.digest(acceptance))
            self.assertEqual(original, {"state": "seeded", "learnharness_version": "0.7.0", "identity": "keep"})

    def test_rebind_refuses_uncertain_operation_without_writing(self):
        with mock.patch.object(RUNNER, "write_state") as write:
            with self.assertRaisesRegex(RuntimeError, "uncertain outcome"):
                RUNNER.rebind(Path("/unused"), {"state": "operation-in-progress"}, Path("/a"), Path("/b"))
            write.assert_not_called()

    def test_rebind_refuses_unverified_private_console_without_writing(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            ordinary = root / "ordinary.AppImage"
            acceptance = root / "PRIVATE-ACCEPTANCE.AppImage"
            ordinary.write_bytes(b"ordinary")
            acceptance.write_bytes(b"unverified")
            ordinary_probe = mock.Mock(returncode=64, stderr="absent from production builds")
            private_probe = mock.Mock(returncode=64, stdout="")
            with (mock.patch.object(RUNNER, "environment", return_value={}),
                  mock.patch.object(RUNNER.subprocess, "run", side_effect=[ordinary_probe, private_probe]),
                  mock.patch.object(RUNNER, "write_state") as write):
                with self.assertRaisesRegex(RuntimeError, "console probe"):
                    RUNNER.rebind(root, {"state": "seeded"}, ordinary, acceptance)
                write.assert_not_called()


if __name__ == "__main__":
    unittest.main()
