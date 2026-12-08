import importlib.util
from pathlib import Path
import sys
import tempfile
import unittest
from unittest import mock

SCRIPTS=Path(__file__).resolve().parent.parent/'scripts'
sys.path.insert(0,str(SCRIPTS))
from check_release import failures,REQUIRED,OUTSTANDING,VERSION
from publish_release import collect_assets,verify_public_appimages,LINUX_ASSETS

class ReleasePolicyTests(unittest.TestCase):
    def test_missing_gate_schema_cannot_pass(self):
        for value in ({},{'version':VERSION},None,[]):self.assertTrue(failures(value))
        complete=dict.fromkeys(REQUIRED,True);complete.update(dict.fromkeys(OUTSTANDING,False));complete['version']=VERSION
        self.assertEqual(failures(complete),[])
        complete['dependency_redistribution_verified']=False
        self.assertIn('dependency_redistribution_verified',failures(complete))
        complete['dependency_redistribution_verified']=True
        complete['unexpected']=True;self.assertTrue(failures(complete))
    def test_only_verified_platform_installers_are_eligible(self):
        with tempfile.TemporaryDirectory() as temporary:
            root=Path(temporary)
            for name in LINUX_ASSETS | {'HarnessSync.exe','HarnessSync.dmg'}:(root/name).write_bytes(b'invented test artifact, not an installer')
            self.assertEqual({p.name for p in collect_assets(root,{'linux':True,'windows':False,'macos':False})},LINUX_ASSETS)
            with self.assertRaises(ValueError):collect_assets(root,{'linux':False,'windows':True,'macos':True})
    def test_source_bundle_is_not_a_linux_installer(self):
        with tempfile.TemporaryDirectory() as temporary:
            root=Path(temporary);(root/'source.tar.gz').write_bytes(b'invented source')
            with self.assertRaises(ValueError):collect_assets(root,{'linux':True,'windows':False,'macos':False})
    def test_prior_bundle_installers_are_not_published_with_v1(self):
        with tempfile.TemporaryDirectory() as temporary:
            root=Path(temporary)
            for name in LINUX_ASSETS | {'LearnHarness-Sync_0.3.0-beta.1_amd64.AppImage'}:
                (root/name).write_bytes(b'disposable fixture')
            self.assertEqual({p.name for p in collect_assets(root,{'linux':True,'windows':False,'macos':False})},LINUX_ASSETS)
    def test_private_acceptance_artifact_blocks_release_collection(self):
        with tempfile.TemporaryDirectory() as temporary:
            root=Path(temporary)
            for name in LINUX_ASSETS:(root/name).write_bytes(b'ordinary fixture')
            (root/'LearnHarness-Sync_0.2.0-alpha.1_PRIVATE-ACCEPTANCE.AppImage').write_bytes(b'private fixture')
            with self.assertRaisesRegex(ValueError,'Private acceptance'):
                collect_assets(root,{'linux':True,'windows':False,'macos':False})
    def test_feature_enabled_appimage_cannot_be_released_when_renamed(self):
        candidate=Path('/tmp/renamed.AppImage')
        with mock.patch('publish_release.subprocess.run') as run:
            run.return_value=mock.Mock(returncode=64,stderr='The test-only peer console requires explicit acceptance mode.')
            with self.assertRaisesRegex(ValueError,'private acceptance console'):
                verify_public_appimages([candidate])
            run.return_value=mock.Mock(returncode=64,stderr='This test-only peer console is absent from production builds.')
            verify_public_appimages([candidate])
