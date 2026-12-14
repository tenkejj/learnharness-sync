# Provider sign-in

LearnHarness Sync does not provide an AI account. The exact qualified LearnHarness 0.7.0 or 0.8.0 AppImage owns provider sign-in inside its separate managed profile. Sign in on each computer where you study. API-key providers remain available there.

## ChatGPT plan connection

1. Open **LearnHarness → Open managed LearnHarness** in Sync.
2. In LearnHarness, choose its ChatGPT provider and start sign-in. The managed launcher opens the official `https://auth.openai.com/api/accounts/authorize` request in your usual browser.
3. Finish the provider's browser flow. Its callback returns to LearnHarness on an ephemeral `127.0.0.1` port. Select an available model in LearnHarness.
4. Close LearnHarness normally when you finish. Sync captures only qualified conversation and graph records after a clean shutdown.

LearnHarness 0.7.0/0.8.0 handles PKCE, callback state and identity checks, token refresh, persistent local credentials, and account disconnection. Sync's browser bridge accepts only the pinned issuer, scopes, resource, PKCE method and loopback callback shape; other external URLs are refused. The local browser handoff can carry an upstream identity hint in the authorization URL, but Sync does not persist that URL. Provider credentials and account settings stay in that computer's managed profile and never enter a synchronized revision. No Sync cloud account or centralized storage is involved.

The provider decides whether an account, subscription, workspace or model is allowed. A Sync connection does not grant access or turn a ChatGPT subscription into an API key. If sign-in or model use is refused, use LearnHarness's provider status and follow the provider's policy. Sync does not switch silently to an API-key model.

## What is verified

The qualified upstream 0.7.0/0.8.0 source and managed runtime include the browser OAuth implementation. Automated Sync checks cover the browser bridge's allowed and refused URL shapes, the isolated opener to host browser relay with synthetic requests, and exclusion of credential paths from the sync format. A real ChatGPT account sign-in, callback, token refresh and logout on the packaged Sync release require final owner validation; they are not claimed as passed by these disposable tests.

For provider errors, see [Troubleshooting](TROUBLESHOOTING.md). For local credential and transfer boundaries, see [Security](../SECURITY.md).
