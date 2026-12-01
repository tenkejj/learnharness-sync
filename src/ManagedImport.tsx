import { useState } from "react";
import { command } from "./api";
import { useOperation } from "./useEngine";

export function ManagedImport({
  busy,
  statusError,
  run,
  imported,
}: {
  busy: boolean;
  statusError: string;
  run: ReturnType<typeof useOperation>["run"];
  imported: () => void;
}) {
  const [path, setPath] = useState("");
  const [consent, setConsent] = useState(false);
  return (
    <details className="managed-import">
      <summary>Import conversations from an existing profile</summary>
      <p>
        First close your original LearnHarness profile and make a read-only
        Btrfs snapshot of it. Its version must match the verified LearnHarness
        build shown above. Enter the snapshot’s absolute path below. Sync reads
        only supported conversations and knowledge graph data, and refuses an
        occupied managed workspace. The original profile is never changed.
      </p>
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
      />
      <label className="check-row">
        <input
          type="checkbox"
          checked={consent}
          onChange={(event) => setConsent(event.target.checked)}
          disabled={busy}
        />
        I chose a read-only snapshot of my closed LearnHarness profile, verified
        that its version matches this managed workspace, and authorize importing
        supported data into this empty workspace.
      </label>
      <button
        className="primary"
        disabled={
          busy || !!statusError || !consent || !path.trim().startsWith("/")
        }
        onClick={() =>
          void run(async () => {
            await command("managed_import", {
              path: path.trim(),
              confirmed: true,
            });
            setConsent(false);
            imported();
          })
        }
      >
        Import supported data
      </button>
    </details>
  );
}
