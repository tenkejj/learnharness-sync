import { useEffect, useState } from "react";
import { loadSettings, type Configuration } from "./api";
import { ErrorNotice } from "./Controls";
import { ManagedSession } from "./ManagedSession";

export function LearnHarnessWorkspace() {
  const [config, setConfig] = useState<Configuration | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    let active = true;
    loadSettings()
      .then((value) => {
        if (active) setConfig(value);
      })
      .catch((cause) => {
        if (active)
          setError(
            cause instanceof Error
              ? cause.message
              : "Compatibility check failed.",
          );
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
        <p role="status">Checking LearnHarness compatibility…</p>
      )}
      {config && (
        <>
          <p className="managed-installation" role="status">
            {config.installation}
          </p>
          {config.compatible ? (
            <>
              <p className="managed-limit">
                {config.installation.startsWith("LearnHarness 0.7.0 verified")
                  ? "Sign in to your AI provider inside the managed LearnHarness window on each computer. Provider credentials and device settings stay on that computer; only supported text conversations and knowledge graph records can be sent."
                  : "LearnHarness 0.6.1 supports only the reviewed offline test-model contract. For online provider conversations, install the reviewed 0.7.0 AppImage. Credentials and device settings are never sent."}
              </p>
              <ManagedSession
                online={config.installation.startsWith(
                  "LearnHarness 0.7.0 verified",
                )}
              />
            </>
          ) : (
            <section className="managed-unavailable">
              <h2>Install a verified LearnHarness build</h2>
              <p>
                Place the reviewed LearnHarness 0.7.0 AppImage in
                ~/Applications, then return here. This workspace has its own
                profile and never opens your ordinary LearnHarness profile.
              </p>
            </section>
          )}
        </>
      )}
    </div>
  );
}
