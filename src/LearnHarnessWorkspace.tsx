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
          <h1>Sync LearnHarness</h1>
          <p>
            Work in a separate managed profile. Send a verified copy to a paired
            computer, then review and apply it there.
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
                This build supports only the reviewed offline test model.
                Provider sign-in and other models are not supported.
              </p>
              <ManagedSession />
            </>
          ) : (
            <section className="managed-unavailable">
              <h2>Install a verified LearnHarness build</h2>
              <p>
                Place the reviewed LearnHarness 0.7.0 AppImage in
                ~/Applications, then return here. Your ordinary LearnHarness
                profile will stay separate.
              </p>
            </section>
          )}
        </>
      )}
    </div>
  );
}
