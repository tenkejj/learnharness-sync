import { useEffect, useState } from "react";
import {
  command,
  loadSettings,
  loadUpstreamCompatibility,
  type Configuration,
  type UpstreamCompatibility,
} from "./api";
import { ErrorNotice } from "./Controls";
import { ManagedSession } from "./ManagedSession";

export function LearnHarnessWorkspace() {
  const [config, setConfig] = useState<Configuration | null>(null);
  const [error, setError] = useState("");
  const [upstream, setUpstream] = useState<UpstreamCompatibility | null>(null);
  const [busy, setBusy] = useState(false);
  const [preparing, setPreparing] = useState(true);

  async function refresh() {
    const [settings, status] = await Promise.all([
      loadSettings(),
      loadUpstreamCompatibility(),
    ]);
    setConfig(settings);
    setUpstream(status);
  }

  async function changeUpstream(
    action: "managed_upgrade" | "managed_rollback",
  ) {
    setBusy(true);
    setError("");
    try {
      await command(action, { confirmed: true });
      await refresh();
    } catch (cause) {
      setError(
        cause instanceof Error
          ? cause.message
          : "Upstream version change failed.",
      );
    } finally {
      setBusy(false);
    }
  }

  useEffect(() => {
    let active = true;
    Promise.all([loadSettings(), loadUpstreamCompatibility()])
      .then(([settings, status]) => {
        if (active) {
          setConfig(settings);
          setUpstream(status);
        }
      })
      .catch((cause) => {
        if (active)
          setError(
            cause instanceof Error
              ? cause.message
              : "Compatibility check failed.",
          );
      });
    loadUpstreamCompatibility(true)
      .then(() => Promise.all([loadSettings(), loadUpstreamCompatibility()]))
      .then(([settings, status]) => {
        if (active) {
          setConfig(settings);
          setUpstream(status);
          setError("");
          setPreparing(false);
        }
      })
      .catch((cause) => {
        if (active) {
          setError(
            cause instanceof Error
              ? cause.message
              : "Could not prepare the qualified LearnHarness build.",
          );
          setPreparing(false);
        }
      });
    return () => {
      active = false;
    };
  }, []);

  return (
    <div className="learnharness-page">
      <header className="page-heading">
        <div>
          <h1>Your LearnHarness workspace</h1>
          <p>
            Open LearnHarness here to study. When you close it, Sync saves
            supported conversations and shares them with your paired devices if
            automatic synchronization is on.
          </p>
        </div>
      </header>
      <ErrorNotice error={error} />
      {!config && !error && (
        <p role="status">Checking the qualified LearnHarness build…</p>
      )}
      {config && (
        <>
          <p className="managed-installation" role="status">
            {config.installation}
          </p>
          {upstream && (
            <section
              className="managed-unavailable"
              aria-label="Upstream compatibility"
            >
              <h2>Upstream compatibility</h2>
              <p>
                {upstream.selected_cached
                  ? "Managed LearnHarness"
                  : "Qualified download target"}{" "}
                {upstream.selected} · latest qualified{" "}
                {upstream.latest_qualified}
              </p>
              {preparing && (
                <p role="status">
                  Preparing the latest reviewed AppImage in Sync’s private
                  cache…
                </p>
              )}
              <p>
                Sync downloads exact reviewed AppImages into its private cache.
                Your ordinary LearnHarness installation and profile are
                separate.
              </p>
              {upstream.selected !== upstream.latest_qualified &&
                upstream.builds.some(
                  (build) =>
                    build.version === upstream.latest_qualified &&
                    build.cached &&
                    build.schema ===
                      upstream.builds.find((current) => current.selected)
                        ?.schema,
                ) && (
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => void changeUpstream("managed_upgrade")}
                  >
                    Upgrade managed profile to {upstream.latest_qualified}
                  </button>
                )}
              {upstream.previous &&
                upstream.previous !== upstream.selected &&
                upstream.builds.some(
                  (build) =>
                    build.version === upstream.previous && build.cached,
                ) && (
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => void changeUpstream("managed_rollback")}
                  >
                    Return to retained {upstream.previous} profile
                  </button>
                )}
              {upstream.previous && upstream.previous !== upstream.selected && (
                <p>
                  After upgrading, open and close the managed window to complete
                  application readback. Returning to the previous profile keeps
                  the newer vault for recovery; later changes do not move
                  backward.
                </p>
              )}
            </section>
          )}
          {config.compatible ? (
            <>
              <p className="managed-limit">
                {upstream?.selected !== "0.6.1"
                  ? "Sign in to your AI provider inside the managed LearnHarness window on each computer. Provider credentials and device settings stay on that computer; only supported text conversations and knowledge graph records can be sent."
                  : "LearnHarness 0.6.1 supports only the reviewed offline test-model contract. For online providers, follow the qualified 0.6.1 to 0.7.0 snapshot migration guide. Credentials and device settings are never sent."}
              </p>
              <ManagedSession
                key={upstream?.selected}
                online={upstream?.selected !== "0.6.1"}
                version={upstream?.selected ?? "0.6.1"}
              />
            </>
          ) : (
            <section className="managed-unavailable">
              <h2>Verified LearnHarness build unavailable</h2>
              <p>
                Sync could not prepare its private exact-binary cache. Check the
                compatibility error above and retry opening this workspace.
              </p>
              <button
                type="button"
                disabled={busy || preparing}
                onClick={() => {
                  setBusy(true);
                  setError("");
                  void loadUpstreamCompatibility(true)
                    .then(refresh)
                    .catch((cause) =>
                      setError(
                        cause instanceof Error
                          ? cause.message
                          : "Verified download failed.",
                      ),
                    )
                    .finally(() => setBusy(false));
                }}
              >
                Retry verified download
              </button>
            </section>
          )}
        </>
      )}
    </div>
  );
}
