"""Disposable checks for the managed browser handoff's host-side URL guard."""

from pathlib import Path
import subprocess
import tempfile
import unittest
from urllib.parse import urlencode


HOST = Path(__file__).resolve().parent.parent / "src-tauri/managed/host.sh"


def guard_script():
    source = HOST.read_text()
    return source.split("<<'GUARD'\n", 1)[1].split("\nGUARD\n", 1)[0] + "\n"


def url(**changes):
    params = {
        "client_id": "dynamic_agent_client",
        "agent_name_hint": "LearnHarness",
        "ext_agent_host_id": "urn:uuid:00000000-0000-4000-8000-000000000001",
        "response_type": "code",
        "redirect_uri": "http://127.0.0.1:41234/auth/callback",
        "scope": "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct",
        "resource": "https://api.openai.com/v1",
        "state": "s" * 43,
        "nonce": "n" * 43,
        "code_challenge_method": "S256",
        "code_challenge": "c" * 43,
    }
    params.update(changes)
    return "https://auth.openai.com/api/accounts/authorize?" + urlencode(params)


class ManagedOAuthBridgeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temp = tempfile.TemporaryDirectory(prefix="harnesssync-oauth-guard-")
        cls.guard = Path(cls.temp.name) / "guard"
        cls.guard.write_text(guard_script())

    @classmethod
    def tearDownClass(cls):
        cls.temp.cleanup()

    def allowed(self, target):
        return subprocess.run(
            ["bash", "-euo", "pipefail", "-c", 'source "$1"; oauth_url_allowed "$2"',
             "guard-test", str(self.guard), target],
            capture_output=True, timeout=5,
        ).returncode == 0

    def test_exact_upstream_pkce_loopback_request_passes(self):
        self.assertTrue(self.allowed(url()))

    def test_remote_or_changed_callback_is_refused(self):
        for redirect in ("https://example.invalid/callback", "http://localhost:41234/auth/callback",
                         "http://127.0.0.1:41234/other", "http://127.0.0.1:65536/auth/callback"):
            with self.subTest(redirect=redirect):
                self.assertFalse(self.allowed(url(redirect_uri=redirect)))

    def test_wrong_origin_scope_or_pkce_is_refused(self):
        self.assertFalse(self.allowed(url().replace("auth.openai.com", "auth.openai.com.evil.invalid")))
        self.assertFalse(self.allowed(url(scope="openid profile")))
        self.assertFalse(self.allowed(url(code_challenge_method="plain")))
        self.assertFalse(self.allowed(url() + "&redirect_uri=https%3A%2F%2Fexample.invalid"))
        self.assertFalse(self.allowed(url() + "&extra=1"))
        self.assertFalse(self.allowed(url() + "#fragment"))
        self.assertFalse(self.allowed(url() + "\nhttps://example.invalid"))


if __name__ == "__main__":
    unittest.main()
