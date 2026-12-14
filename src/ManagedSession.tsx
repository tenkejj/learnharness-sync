import { useEffect, useState } from "react";
import {
  command,
  previewManagedConflicts,
  type ManagedConflictPreview,
} from "./api";
import { ErrorNotice } from "./Controls";
import { ManagedImport } from "./ManagedImport";
import { useOperation } from "./useEngine";

type ReceivedRevisionData = { revision: string; files: number; bytes: number };
type ConflictChoice = "local" | "incoming";

function ReceivedRevision({
  revision,
  idle,
  statusError,
  onApplied,
}: {
  revision: ReceivedRevisionData;
  idle: boolean;
  statusError: string;
  onApplied: (outcome: "kept_local" | "awaiting_readback") => void;
}) {
  const [preview, setPreview] = useState<ManagedConflictPreview | null>(null);
  const [previewError, setPreviewError] = useState("");
  const [choices, setChoices] = useState<Record<string, ConflictChoice>>({});
  const [consent, setConsent] = useState(false);
  const { busy, error, run } = useOperation();

  useEffect(() => {
    let active = true;
    previewManagedConflicts(revision.revision)
      .then((value) => {
        if (active) setPreview(value);
      })
      .catch((cause) => {
        if (active)
          setPreviewError(
            cause instanceof Error
              ? cause.message
              : "This received revision could not be reviewed.",
          );
      });
    return () => {
      active = false;
    };
  }, [revision.revision]);

  const conflicts = preview?.conflicts ?? [];
  const complete = conflicts.every((item) => choices[item.path]);
  const deletes = conflicts.some(
    (item) => item.deletion && choices[item.path] === "incoming",
  );
  const reload = () =>
    void run(async () => {
      setPreview(null);
      setPreviewError("");
      setChoices({});
      setConsent(false);
      setPreview(await previewManagedConflicts(revision.revision));
    });
  const submit = () =>
    void run(async () => {
      if (!preview || !idle || !consent || !complete) return;
      let outcome: "kept_local" | "awaiting_readback" = "awaiting_readback";
      if (conflicts.length) {
        const result = await command<{
          state: string;
          applied: boolean;
          application_verified: boolean;
        }>("managed_resolve_conflict", {
          revision: revision.revision,
          current_revision: preview.current_revision,
          current_generation_digest: preview.current_generation_digest,
          resolutions: conflicts.map((item) => ({
            path: item.path,
            choice: choices[item.path],
          })),
          confirmed: true,
        });
        if (
          result?.applied !== true ||
          !(
            (result.state === "awaiting_readback" &&
              result.application_verified === false) ||
            (result.state === "kept_local" &&
              result.application_verified === true)
          )
        )
          throw new Error("The resolution result could not be verified.");
        outcome = result.state;
      } else {
        const result = await command<{ state: string; applied: boolean }>(
          "managed_apply",
          {
            revision: revision.revision,
            confirmed: true,
          },
        );
        if (result?.state !== "awaiting_readback" || result.applied !== true)
          throw new Error("The apply result could not be verified.");
      }
      setConsent(false);
      onApplied(outcome);
    });

  return (
    <div className="managed-staged">
      <p>
        {revision.files} files · {revision.bytes.toLocaleString()} bytes ·{" "}
        <code>{revision.revision.slice(0, 12)}</code>
      </p>
      {!preview && !previewError && (
        <p role="status">Checking this revision for conflicts…</p>
      )}
      <ErrorNotice error={previewError || error} />
      {(previewError || error) && (
        <button className="secondary" disabled={busy} onClick={reload}>
          Check received revision again
        </button>
      )}
      {preview && conflicts.length > 0 && (
        <div className="managed-conflicts">
          <h4>Choose what to keep</h4>
          <p>
            {conflicts.length} record
            {conflicts.length === 1 ? " differs" : "s differ"}. Both versions
            remain preserved. Choose one result for every record.
          </p>
          {conflicts.map((item, index) => (
            <fieldset key={item.path}>
              <legend>
                Record {index + 1}: <code>{item.path}</code>
              </legend>
              <label className="choice-row">
                <input
                  type="radio"
                  name={`conflict-${revision.revision}-${index}`}
                  checked={choices[item.path] === "local"}
                  onChange={() =>
                    setChoices((current) => ({
                      ...current,
                      [item.path]: "local",
                    }))
                  }
                  disabled={!idle || busy}
                />
                Keep this computer’s record
              </label>
              <label className="choice-row">
                <input
                  type="radio"
                  name={`conflict-${revision.revision}-${index}`}
                  checked={choices[item.path] === "incoming"}
                  onChange={() =>
                    setChoices((current) => ({
                      ...current,
                      [item.path]: "incoming",
                    }))
                  }
                  disabled={!idle || busy}
                />
                {item.deletion
                  ? "Accept deletion from the other computer"
                  : "Use the other computer’s record"}
              </label>
            </fieldset>
          ))}
        </div>
      )}
      {preview && idle && (
        <>
          <label className="check-row">
            <input
              type="checkbox"
              checked={consent}
              onChange={(event) => setConsent(event.target.checked)}
              disabled={busy}
            />
            {conflicts.length
              ? deletes
                ? "I reviewed every choice. Selected records will be deleted from this managed workspace; a backup is kept."
                : "I reviewed every choice and authorize applying the resolved revision with a backup."
              : "I authorize applying this verified revision with a backup. I will reopen LearnHarness to verify it."}
          </label>
          <button
            className="primary"
            disabled={busy || !!statusError || !consent || !complete}
            onClick={submit}
          >
            {conflicts.length
              ? "Apply reviewed choices"
              : "Apply verified revision"}
          </button>
        </>
      )}
      {preview && !idle && (
        <p role="status">Close LearnHarness before applying this revision.</p>
      )}
    </div>
  );
}

export function ManagedSession({
  online,
  version,
}: {
  online: boolean;
  version: string;
}) {
  const [state, setState] = useState("");
  const [automatic, setAutomatic] = useState<{
    enabled: boolean;
    paused: boolean;
    error: string | null;
  } | null>(null);
  const [confirmed, setConfirmed] = useState(false);
  const [statusError, setStatusError] = useState("");
  const [peers, setPeers] = useState<{ id: string; name: string }[]>([]);
  const [peer, setPeer] = useState("");
  const [exportConsent, setExportConsent] = useState(false);
  const [exportReceipt, setExportReceipt] = useState<{
    files: number;
    bytes: number;
    applied: false;
  } | null>(null);
  const [appliedRevision, setAppliedRevision] = useState("");
  const [resolutionNotice, setResolutionNotice] = useState("");
  const [staged, setStaged] = useState<
    { revision: string; files: number; bytes: number }[]
  >([]);
  const { busy, error, run } = useOperation();
  const idle = state === "saved" || state === "verified";
  useEffect(() => {
    let live = true;
    async function refresh() {
      try {
        const value = await command<string>("managed_status");
        const status = await command<{
          transport?: {
            peers?: { id: string; name: string; trusted?: boolean }[];
          };
          managed_exports?: {
            revision: string;
            files: number;
            bytes: number;
          }[];
          automatic_sync?: {
            enabled: boolean;
            paused: boolean;
            error: string | null;
          };
        }>("status");
        const paired = (status.transport?.peers ?? [])
          .filter((p) => p.trusted !== false)
          .map(({ id, name }) => ({ id, name }));
        if (live) {
          setState(value);
          setPeers(paired);
          setStaged(status.managed_exports ?? []);
          setAutomatic(status.automatic_sync ?? null);
          setPeer((current) =>
            paired.some((p) => p.id === current)
              ? current
              : (paired[0]?.id ?? ""),
          );
          setStatusError("");
        }
      } catch (e) {
        if (live) setStatusError(String(e));
      }
    }
    void refresh();
    const timer = window.setInterval(() => void refresh(), 4000);
    return () => {
      live = false;
      window.clearInterval(timer);
    };
  }, []);
  return (
    <section className="managed-session">
      <p>
        {online
          ? "Open LearnHarness here and sign in to your AI provider on this computer."
          : "Open LearnHarness here to work in the reviewed offline profile."}{" "}
        Your ordinary profile stays untouched.
      </p>
      <p role="status">
        {state === "active"
          ? "LearnHarness is open. Close its window when you finish; Sync saves supported changes after a clean shutdown."
          : state === "recovery"
            ? "The previous session did not finish saving. Recover the last clean version to continue."
            : state === "new"
              ? "Start by opening LearnHarness. Close it normally before importing or receiving data."
              : state === "saved"
                ? "Workspace saved. Supported changes can now sync with paired computers."
                : state === "awaiting-readback"
                  ? "Data is backed up and staged in this workspace. Reopen LearnHarness and close it normally to verify the result."
                  : state === "verified"
                    ? "LearnHarness reopened and verified the applied data."
                    : ""}
      </p>
      {automatic && (
        <p className="managed-auto-status" role="status">
          {automatic.error
            ? `Automatic sync needs attention: ${automatic.error}`
            : automatic.paused
              ? automatic.enabled
                ? "Automatic sync is waiting for LearnHarness to close or for a change to be reviewed."
                : "Automatic sync is off. You can turn it on in Settings."
              : "Automatic sync is on. Close LearnHarness when you finish to save and share supported changes."}
        </p>
      )}
      {state === "recovery" && (
        <div className="managed-recovery">
          <p>
            Interrupted files are kept separately. Recovery opens the last clean
            version, or an empty profile if this was your first session.
          </p>
          <label className="check-row">
            <input
              type="checkbox"
              checked={confirmed}
              onChange={(e) => setConfirmed(e.target.checked)}
            />
            I understand which version will open.
          </label>
        </div>
      )}
      <button
        className="primary"
        disabled={
          busy ||
          !!statusError ||
          !state ||
          state === "active" ||
          (state === "recovery" && !confirmed)
        }
        onClick={() =>
          void run(async () => {
            if (state === "recovery") {
              await command("managed_recover", { confirmed });
              setConfirmed(false);
            } else {
              await command("managed_launch");
            }
            setState(await command<string>("managed_status"));
          })
        }
      >
        {state === "recovery"
          ? "Recover last clean version"
          : state === "awaiting-readback"
            ? "Reopen to verify data"
            : state === "active"
              ? "LearnHarness is open"
              : "Open LearnHarness"}
      </button>
      {idle && (
        <ManagedImport
          online={online}
          version={version}
          busy={busy}
          statusError={statusError}
          run={run}
          imported={() => setState("awaiting-readback")}
        />
      )}
      {idle && peers.length > 0 && (
        <details className="managed-export">
          <summary>Send manually</summary>
          <label htmlFor="managed-export-peer">Paired computer</label>
          <select
            id="managed-export-peer"
            value={peer}
            onChange={(e) => {
              setPeer(e.target.value);
              setExportReceipt(null);
            }}
            disabled={busy}
          >
            {peers.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
          <label className="check-row">
            <input
              type="checkbox"
              checked={exportConsent}
              onChange={(e) => setExportConsent(e.target.checked)}
            />
            I authorize sending my managed conversations and supported knowledge
            graph records to this paired device.
          </label>
          <button
            className="primary"
            disabled={busy || !peer || !exportConsent || !!statusError}
            onClick={() =>
              void run(async () => {
                const result = await command<{
                  files: number;
                  bytes: number;
                  applied: false;
                }>("managed_export", { device: peer, consent: true });
                setExportReceipt(result);
                setExportConsent(false);
              })
            }
          >
            Send verified copy
          </button>
          {exportReceipt && (
            <p role="status">
              Transfer verified and ready to review on the paired device (
              {exportReceipt.files} files,{" "}
              {exportReceipt.bytes.toLocaleString()} bytes). Open LearnHarness
              Sync there to apply it.
            </p>
          )}
        </details>
      )}
      {idle && peers.length === 0 && (
        <p className="managed-no-peer">
          To send this workspace to another computer, first add and approve that
          computer in Devices.
        </p>
      )}
      {staged.length > 0 && (
        <div className="managed-export">
          <h3>Received changes</h3>
          {resolutionNotice && <p role="status">{resolutionNotice}</p>}
          <p>
            Received revisions are verified before use. Sync applies compatible
            changes when the workspace is closed. Different edits to the same
            record wait here for your decision. A backup is made before changes
            reach LearnHarness.
          </p>
          {staged
            .filter((revision) => revision.revision !== appliedRevision)
            .map((revision) => (
              <ReceivedRevision
                key={revision.revision}
                revision={revision}
                idle={idle}
                statusError={statusError}
                onApplied={(outcome) => {
                  setAppliedRevision(revision.revision);
                  setState(
                    outcome === "kept_local" ? "saved" : "awaiting-readback",
                  );
                  setResolutionNotice(
                    outcome === "kept_local"
                      ? "This computer’s records were kept. The incoming revision remains preserved for recovery."
                      : "Changes were backed up and applied. Reopen LearnHarness and close it normally to verify the result.",
                  );
                }}
              />
            ))}
          {state === "awaiting-readback" && (
            <p role="status">
              The managed profile is updated and backed up. Open LearnHarness
              and close it cleanly to confirm application-level readback.
            </p>
          )}
        </div>
      )}
      <ErrorNotice error={error || statusError} />
    </section>
  );
}
