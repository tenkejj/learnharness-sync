import { useState } from "react";
import { command } from "./api";
import { useOperation } from "./useEngine";

export function ManagedImport({
  online,
  version,
  busy,
  statusError,
  run,
  imported,
}: {
  online: boolean;
  version: string;
  busy: boolean;
  statusError: string;
  run: ReturnType<typeof useOperation>["run"];
  imported: () => void;
}) {
  const [path, setPath] = useState("");
  const [consent, setConsent] = useState(false);
  const [sourceVersion, setSourceVersion] = useState(version);
  const migrating = version === "0.7.0" && sourceVersion === "0.6.1";
  return (
    <details className="managed-import">
      <summary>Bring in existing conversations</summary>
      <p>
        This optional import reads a snapshot of your original profile. It
        leaves that profile untouched and refuses an occupied managed workspace.
      </p>
      <ol className="import-prep">
        <li>
          Close your original LearnHarness and make a read-only Btrfs snapshot.
        </li>
        <li>
          Check its LearnHarness version yourself; the records cannot prove it.
        </li>
      </ol>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void run(async () => {
            await command("managed_import", {
              path: path.trim(),
              source_format:
                sourceVersion === "0.6.1"
                  ? "learnharness-0.6.1-disposable-v1"
                  : "learnharness-0.7.0-disposable-v1",
              confirmed: true,
            });
            setConsent(false);
            imported();
          });
        }}
      >
        {online ? (
          <>
            <label htmlFor="managed-import-version">
              Snapshot LearnHarness version
            </label>
            <select
              id="managed-import-version"
              value={sourceVersion}
              onChange={(event) => {
                setSourceVersion(event.target.value);
                setConsent(false);
              }}
              disabled={busy}
            >
              <option value={version}>{version} — same version</option>
              {version === "0.7.0" && (
                <option value="0.6.1">0.6.1 — migrate to 0.7.0</option>
              )}
            </select>
          </>
        ) : (
          <p className="secondary-copy">
            This managed build accepts only a reviewed 0.6.1 snapshot.
          </p>
        )}
        <label htmlFor="managed-import-path">Read-only snapshot path</label>
        <input
          id="managed-import-path"
          type="text"
          spellCheck={false}
          autoComplete="off"
          placeholder="/absolute/path/to/read-only-snapshot"
          value={path}
          onChange={(event) => setPath(event.target.value)}
          disabled={busy}
          required
          aria-describedby="managed-import-help"
        />
        <p id="managed-import-help" className="secondary-copy">
          Enter the absolute path to the snapshot root.{" "}
          {migrating
            ? "Migration accepts only reviewed 0.6.1 conversations and knowledge graph records into an empty 0.7.0 workspace. Unsupported records stop the import."
            : "Only supported conversations and knowledge graph records can be imported. Unsupported records stop the import."}
        </p>
        <label className="check-row">
          <input
            type="checkbox"
            checked={consent}
            onChange={(event) => setConsent(event.target.checked)}
            disabled={busy}
          />
          I checked the snapshot and its version, and authorize{" "}
          {migrating ? "migration" : "import"} into this empty managed
          workspace.
        </label>
        <button
          className="primary"
          type="submit"
          disabled={
            busy || !!statusError || !consent || !path.trim().startsWith("/")
          }
        >
          Import supported data
        </button>
      </form>
    </details>
  );
}
