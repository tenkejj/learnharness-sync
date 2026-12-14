import { useEffect, useState } from "react";
import {
  Bug,
  ChevronDown,
  FlaskConical,
  Info,
  Network,
  Save,
  ShieldCheck,
  SlidersHorizontal,
} from "lucide-react";
import {
  checkForUpdate,
  command,
  installSignedUpdate,
  loadSettings,
  when,
  type Configuration,
  type Status,
  type UpdateCheck,
} from "./api";
import { ErrorNotice } from "./Controls";
import { useOperation } from "./useEngine";
import packageInfo from "../package.json";
function countLabel(value: number, noun: string) {
  return `${value} ${noun}${value === 1 ? "" : "s"}`;
}
function Updates() {
  const [check, setCheck] = useState<UpdateCheck | null>(null);
  const [consent, setConsent] = useState(false);
  const [installed, setInstalled] = useState("");
  const { busy, error, run } = useOperation();
  return (
    <section className="updates">
      <h3>Updates</h3>
      <p className="secondary-copy">
        Check for a signed release. AppImage updates can be installed here when
        this is a writable copy you own. Package installs use their package
        manager.
      </p>
      <button
        className="secondary"
        disabled={busy}
        onClick={() =>
          void run(async () => {
            setCheck(null);
            setConsent(false);
            setInstalled("");
            setCheck(await checkForUpdate());
          })
        }
      >
        {busy && !check ? "Checking…" : "Check for updates"}
      </button>
      <ErrorNotice error={error} />
      {check && (
        <div className="update-result">
          <strong role="status">
            {check.available
              ? `Version ${check.version} is available`
              : "No newer signed release found"}
          </strong>
          <p>{check.message}</p>
          {check.available && check.method === "package_manager" && (
            <p>
              Update with the same package manager you used to install
              LearnHarness Sync.
            </p>
          )}
          {check.available &&
            check.method === "appimage" &&
            !check.installable && (
              <p>
                This AppImage cannot be replaced from here. Get the signed
                release from{" "}
                <a
                  href="https://github.com/tenkejj/learnharness-sync/releases"
                  target="_blank"
                  rel="noopener noreferrer"
                >
                  GitHub Releases
                </a>
                .
              </p>
            )}
          {check.available &&
            check.method === "appimage" &&
            check.installable &&
            !installed && (
              <>
                <label className="check-row">
                  <input
                    type="checkbox"
                    checked={consent}
                    onChange={(event) => setConsent(event.target.checked)}
                    disabled={busy}
                  />
                  I authorize replacing this AppImage with the verified signed
                  update. I will restart Sync afterward.
                </label>
                <button
                  className="primary"
                  disabled={busy || !consent}
                  onClick={() =>
                    void run(async () => {
                      await installSignedUpdate(check.version!);
                      setInstalled(check.version!);
                      setConsent(false);
                    })
                  }
                >
                  {busy ? "Installing…" : `Install version ${check.version}`}
                </button>
              </>
            )}
        </div>
      )}
      {installed && (
        <p role="status">
          Version {installed} is installed. Restart Sync to use it.
        </p>
      )}
    </section>
  );
}
function BackupInspection() {
  const [path, setPath] = useState("");
  const [result, setResult] = useState("");
  const { busy, error, run } = useOperation();
  return (
    <section>
      <h3>Check a LearnHarness backup</h3>
      <p>
        Inspect the narrow reviewed LearnHarness record subset locally. Choose a
        read-only Btrfs backup containing LearnHarness data. Only counts appear
        here; this does not verify its version or import it.
      </p>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          setResult("");
          void run(async () => {
            const counts = await command<Record<string, number>>(
              "inspect_learnharness_backup",
              { path },
            );
            if (
              !counts ||
              !["sessions", "propositions", "chains"].every(
                (key) => Number.isSafeInteger(counts[key]) && counts[key] >= 0,
              )
            )
              throw new Error("The inspection result could not be verified.");
            setResult(
              `Matches the tested format. Found ${countLabel(counts.sessions, "session")}, ${countLabel(counts.propositions, "proposition")} and ${countLabel(counts.chains, "chain")}.`,
            );
          });
        }}
      >
        <label>
          Backup root
          <input
            required
            maxLength={4096}
            value={path}
            disabled={busy}
            onChange={(event) => {
              setPath(event.target.value);
              setResult("");
            }}
          />
        </label>
        <button
          className="secondary"
          type="submit"
          disabled={busy || !path.startsWith("/")}
        >
          {busy ? "Inspecting…" : "Inspect backup"}
        </button>
      </form>
      <ErrorNotice error={error} />
      <p role="status">{result}</p>
    </section>
  );
}
function Developer({ changed }: { changed: () => Promise<void> }) {
  const [text, setText] = useState("");
  const [message, setMessage] = useState("");
  const { busy, error, run } = useOperation();
  return (
    <section className="developer-panel">
      <h3>
        <FlaskConical size={22} aria-hidden="true" />
        Manual test fixture
      </h3>
      <p>
        Invented notes only. Saving creates a revision shared automatically with
        trusted online devices. Separate edits can create a preserved conflict.
      </p>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          void run(async () => {
            await command("initialize_synthetic", { confirmed: true });
            await command("synthetic_edit", { text });
            setMessage(
              "Test revision saved. Peer verification is reported separately on Home.",
            );
            await changed();
          });
        }}
      >
        <label>
          Invented note
          <textarea
            rows={3}
            maxLength={65536}
            required
            value={text}
            onChange={(e) => setText(e.target.value)}
          />
        </label>
        <button disabled={busy || !text.trim()} type="submit">
          <Save aria-hidden="true" />
          Save test revision
        </button>
      </form>
      <ErrorNotice error={error} />
      <p role="status">{message}</p>
    </section>
  );
}
export function SettingsContent({
  data,
  changed,
  reduced,
  setReduced,
}: {
  data: Status;
  changed: () => Promise<void>;
  reduced: boolean;
  setReduced: (v: boolean) => void;
}) {
  const [config, setConfig] = useState<Configuration | null>(null);
  const [loadError, setLoadError] = useState("");
  const [message, setMessage] = useState("");
  const [developer, setDeveloper] = useState(false);
  const [diagnostics, setDiagnostics] = useState(false);
  const { busy, error, run } = useOperation();
  useEffect(() => {
    let active = true;
    loadSettings()
      .then((v) => {
        if (active) setConfig(v);
      })
      .catch((e) => {
        if (active)
          setLoadError(e instanceof Error ? e.message : "Settings unavailable");
      });
    return () => {
      active = false;
    };
  }, []);
  return (
    <div className="settings-content">
      <section>
        <h3>This computer</h3>
        <ErrorNotice error={error || loadError} id="settings-name-error" />
        {config ? (
          <form
            onSubmit={(e) => {
              e.preventDefault();
              void run(async () => {
                await command("save_settings", { name: config.name.trim() });
                setMessage(
                  "Device name saved. Restart LearnHarness Sync to update the nearby discovery name.",
                );
                await changed();
              });
            }}
          >
            <label>
              Device name
              <input
                required
                maxLength={80}
                aria-describedby={error ? "settings-name-error" : undefined}
                aria-invalid={!!error}
                value={config.name}
                onChange={(e) => setConfig({ ...config, name: e.target.value })}
              />
            </label>
            <button
              className="secondary"
              type="submit"
              disabled={busy || !config.name.trim()}
            >
              <Save aria-hidden="true" />
              Save name
            </button>
          </form>
        ) : (
          !loadError && <p role="status">Loading device name…</p>
        )}
        <p role="status">{message}</p>
      </section>
      <section>
        <h3>Automatic synchronization</h3>
        <p className="secondary-copy">
          After you close LearnHarness, Sync saves supported changes and shares
          them with your trusted devices. Incoming changes are applied when the
          managed workspace is closed.
        </p>
        <label className="check-row">
          <input
            type="checkbox"
            checked={data.automatic_sync?.enabled ?? false}
            disabled={busy || !data.automatic_sync}
            onChange={(event) =>
              void run(async () => {
                await command("set_automatic_sync", {
                  enabled: event.target.checked,
                });
                await changed();
              })
            }
          />
          <span>
            <strong>Sync automatically</strong>
            <small>
              {data.automatic_sync?.paused
                ? "Paused while LearnHarness is open or a change needs review."
                : data.automatic_sync?.enabled
                  ? "Active in the background when this computer is running."
                  : "Off. You can still send and apply changes yourself."}
            </small>
          </span>
        </label>
        {data.automatic_sync && (
          <label className="check-row">
            <input
              type="checkbox"
              checked={data.automatic_sync.autostart ?? false}
              disabled={busy}
              onChange={(event) =>
                void run(async () => {
                  await command("set_autostart", {
                    enabled: event.target.checked,
                  });
                  await changed();
                })
              }
            />
            <span>
              <strong>Start Sync when I sign in</strong>
              <small>Keep it available in the system tray.</small>
            </span>
          </label>
        )}
        {data.automatic_sync?.last_activity && (
          <p className="secondary-copy">
            Last sync activity · {when(data.automatic_sync.last_activity)}
          </p>
        )}
        {!!data.automatic_sync?.pending_count && (
          <p className="secondary-copy">
            {countLabel(data.automatic_sync.pending_count, "received change")}{" "}
            waiting for a closed LearnHarness workspace.
          </p>
        )}
        <ErrorNotice error={data.automatic_sync?.error ?? ""} />
      </section>
      <section>
        <h3>Appearance & accessibility</h3>
        <label className="check-row">
          <input
            type="checkbox"
            checked={reduced}
            onChange={(e) => setReduced(e.target.checked)}
          />
          <span>
            <strong>Reduce motion</strong>
            <small>
              Your system’s reduced-motion preference is always respected.
            </small>
          </span>
        </label>
      </section>
      <Updates />
      <details className="advanced">
        <summary>
          <SlidersHorizontal aria-hidden="true" />
          <span>Advanced</span>
          <ChevronDown aria-hidden="true" />
        </summary>
        <div>
          <p className="secondary-copy">
            Connection details and tools for troubleshooting isolated test data.
          </p>
          <button
            className="secondary"
            aria-expanded={diagnostics}
            aria-controls="diagnostics"
            onClick={() => setDiagnostics((v) => !v)}
          >
            <Network aria-hidden="true" />
            Diagnostics
          </button>
          {diagnostics && (
            <section id="diagnostics">
              <dl className="revision-details">
                <dt>Local identity</dt>
                <dd>
                  <code>{data.transport.device_id}</code>
                </dd>
                <dt>Local test storage</dt>
                <dd>
                  <code>{data.data_path}</code>
                </dd>
                <dt>Listening port</dt>
                <dd>{data.listen_port}</dd>
                <dt>Discovery</dt>
                <dd>{data.transport.message}</dd>
                <dt>Verified received</dt>
                <dd>
                  {data.transfer.verified_received_objects} objects ·{" "}
                  {data.transfer.verified_received_bytes.toLocaleString()} bytes
                </dd>
              </dl>
              <pre>{JSON.stringify(data.diagnostics, null, 2)}</pre>
              <ul className="limitations">
                {data.limitations.map((v) => (
                  <li key={v}>{v}</li>
                ))}
              </ul>
            </section>
          )}
          <label className="check-row">
            <input
              type="checkbox"
              checked={developer}
              onChange={(e) => setDeveloper(e.target.checked)}
            />
            <span>
              <strong>
                <Bug size={20} aria-hidden="true" />
                Developer Mode
              </strong>
              <small>
                Show manual fixture editing. Uses invented data only.
              </small>
            </span>
          </label>
          {developer && <Developer changed={changed} />}
          <BackupInspection />
        </div>
      </details>
      <section>
        <h3>LearnHarness compatibility</h3>
        <p role="status">
          {config?.installation ??
            "Checking Sync’s managed LearnHarness build…"}
        </p>
        <p className="secondary-copy">
          {config?.compatible
            ? "The managed profile uses an exact verified executable from Sync’s private cache. A newer build stays separate until its compatibility is reviewed and you choose to upgrade."
            : "Open the LearnHarness workspace while online to download the reviewed build into Sync’s private cache. Existing managed data and trusted devices stay in place."}
        </p>
      </section>
      <section className="about">
        <h3>
          <Info size={21} aria-hidden="true" />
          About LearnHarness Sync
        </h3>
        <p>
          Version {packageInfo.version} · Linux
          <br />
          LearnHarness Sync is an independent, unofficial companion application
          for LearnHarness. It is not affiliated with or endorsed by the
          LearnHarness developers.
        </p>
        <p>
          <ShieldCheck size={20} aria-hidden="true" />
          Synchronization requires a verified LearnHarness managed profile.
        </p>
        <p className="secondary-copy">
          Manrope by The Manrope Project Authors · SIL Open Font License 1.1.
          Icons by Lucide · ISC license.
        </p>
      </section>
    </div>
  );
}
