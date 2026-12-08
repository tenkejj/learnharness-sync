//! Device-local receipts for managed profile synchronization.
//! Only complete, clean managed captures become outgoing revisions.
use harness_sync_native::{learnharness_export, storage, Engine};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::Arc,
};

static GATE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const MAX_LOCAL_HISTORY: usize = 1024;

fn autostart_path() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or("HOME is unavailable")?;
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(home).join(".config"));
    if !config.is_absolute() {
        return Err("Configuration directory must be absolute".into());
    }
    Ok(config.join("autostart/learnharness-sync.desktop"))
}

pub fn autostart_enabled() -> bool {
    autostart_path()
        .ok()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .is_some_and(|text| text.contains("X-LearnHarness-Sync-Autostart=true"))
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let path = autostart_path()?;
    if enabled {
        let exe = std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .unwrap_or(std::env::current_exe().map_err(|e| e.to_string())?);
        let exe = exe.to_str().ok_or("Executable path is not UTF-8")?;
        if exe.chars().any(|c| c == '\n' || c == '\r') {
            return Err("Executable path has unsafe characters".into());
        }
        let quoted = exe.replace('\\', "\\\\").replace('"', "\\\"");
        std::fs::create_dir_all(path.parent().ok_or("Autostart directory missing")?)
            .map_err(|e| e.to_string())?;
        if path.is_symlink() {
            return Err("Autostart entry is a symlink".into());
        }
        let entry = format!("[Desktop Entry]\nType=Application\nName=LearnHarness Sync\nExec=\"{quoted}\" --background\nTerminal=false\nX-GNOME-Autostart-enabled=true\nX-LearnHarness-Sync-Autostart=true\n");
        storage::atomic(&path, entry.as_bytes()).map_err(|e| e.to_string())?;
    } else if path.exists() {
        if path.is_symlink() {
            return Err("Autostart entry is a symlink".into());
        }
        let entry = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        if !entry.contains("X-LearnHarness-Sync-Autostart=true") {
            return Err("Autostart entry was not created by Sync".into());
        }
        std::fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub async fn enrich_status(engine: &Arc<Engine>, status: &mut serde_json::Value) {
    status["automatic_sync"]["autostart"] = serde_json::Value::Bool(autostart_enabled());
    if let Ok(root) = root(engine).await {
        if let Ok(journal) = load(&root) {
            let pending = status["managed_exports"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter(|item| {
                            item["revision"].as_str().is_some_and(|revision| {
                                !journal.local_revisions.contains(revision)
                                    && !journal.applied.contains(revision)
                            })
                        })
                        .count()
                })
                .unwrap_or(0);
            status["automatic_sync"]["pending_count"] = serde_json::json!(pending);
            status["automatic_sync"]["last_local_revision"] =
                serde_json::json!(journal.last_local_revision);
            status["automatic_sync"]["last_applied_revision"] =
                serde_json::json!(journal.last_applied_revision);
            status["automatic_sync"]["delivered_to"] = serde_json::json!(journal
                .delivered
                .iter()
                .filter(|(_, revision)| Some(revision.as_str())
                    == journal.last_local_revision.as_deref())
                .map(|(peer, _)| peer)
                .collect::<Vec<_>>());
            if journal.last_activity.is_some() {
                status["automatic_sync"]["last_activity"] =
                    serde_json::json!(journal.last_activity);
            }
        }
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn notify(message: &str) {
    if std::path::Path::new("/usr/bin/notify-send").exists() {
        let _ = std::process::Command::new("/usr/bin/notify-send")
            .args(["LearnHarness Sync", message])
            .spawn();
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    #[serde(default)]
    last_local_revision: Option<String>,
    #[serde(default)]
    pending_local_revision: Option<String>,
    #[serde(default)]
    local_revisions: BTreeSet<String>,
    #[serde(default)]
    local_history: Vec<String>,
    #[serde(default)]
    applied: BTreeSet<String>,
    #[serde(default)]
    last_applied_revision: Option<String>,
    #[serde(default)]
    delivered: BTreeMap<String, String>,
    #[serde(default)]
    last_activity: Option<u64>,
}

async fn root(engine: &Engine) -> Result<PathBuf, String> {
    engine
        .disk(|store| Ok(store.root.clone()))
        .await
        .map_err(|e| e.to_string())
}

fn load(root: &Path) -> Result<Journal, String> {
    let path = root.join("automatic-sync.json");
    if !path.exists() {
        return Ok(Journal::default());
    }
    serde_json::from_slice(&storage::read(&path, storage::MAX_METADATA).map_err(|e| e.to_string())?)
        .map_err(|e| format!("Automatic sync journal is invalid: {e}"))
}

fn save(root: &Path, journal: &Journal) -> Result<(), String> {
    let bytes = serde_json::to_vec(journal).map_err(|e| e.to_string())?;
    if bytes.len() > storage::MAX_METADATA {
        return Err("Automatic sync journal is full; review history before continuing".into());
    }
    storage::atomic(&root.join("automatic-sync.json"), &bytes).map_err(|e| e.to_string())
}

fn ordered_remote_revisions(
    root: &Path,
    staged: Vec<learnharness_export::QuarantinedRevision>,
    journal: &Journal,
) -> Result<Vec<learnharness_export::QuarantinedRevision>, String> {
    let mut remaining = Vec::new();
    for item in staged {
        if journal.local_revisions.contains(&item.revision)
            || journal.applied.contains(&item.revision)
        {
            continue;
        }
        let (manifest, payload) =
            learnharness_export::load(root, &item.revision).map_err(|error| error.to_string())?;
        let content = learnharness_export::ExportManifest::from_payload_for_format(
            &payload,
            &manifest.format,
        )
        .map_err(|error| error.to_string())?
        .revision;
        remaining.push((item, manifest.parents.first().cloned(), content));
    }
    let mut ordered = Vec::new();
    while !remaining.is_empty() {
        let Some(index) = remaining.iter().position(|(_, parent, _)| {
            parent
                .as_ref()
                .is_none_or(|parent| !remaining.iter().any(|(_, _, content)| content == parent))
        }) else {
            return Err("Quarantined LearnHarness revisions have cyclic ancestry".into());
        };
        ordered.push(remaining.remove(index).0);
    }
    Ok(ordered)
}

fn undelivered_history<'a>(history: &'a [String], delivered: Option<&str>) -> &'a [String] {
    let start = delivered
        .and_then(|last| history.iter().position(|revision| revision == last))
        .map_or(0, |position| position + 1);
    &history[start..]
}

pub async fn capture(engine: &Arc<Engine>) -> Result<(), String> {
    let _guard = GATE.lock().await;
    capture_inner(engine).await?;
    tick_inner(engine).await
}

pub async fn mark_applied(engine: &Arc<Engine>, revision: &str) -> Result<(), String> {
    let _guard = GATE.lock().await;
    let root = root(engine).await?;
    let mut journal = load(&root)?;
    journal.applied.insert(revision.to_owned());
    journal.last_applied_revision = Some(revision.to_owned());
    journal.last_activity = Some(now());
    save(&root, &journal)
}

async fn capture_inner(engine: &Arc<Engine>) -> Result<(), String> {
    if !engine.automatic_sync() {
        return Ok(());
    }
    let root = root(engine).await?;
    let mut journal = load(&root)?;
    let (fresh, payload) =
        tauri::async_runtime::spawn_blocking(|| super::managed::capture_for_export(true))
            .await
            .map_err(|_| "Managed capture worker stopped".to_string())??;
    let manifest = if let Some(prior) = &journal.last_local_revision {
        let (previous, previous_payload) = learnharness_export::load(&root, prior).map_err(|e| format!("Previous complete capture is unavailable; automatic deletion detection stopped: {e}"))?;
        learnharness_export::ExportManifest::from_capture_with_parent(
            &payload,
            &previous,
            &previous_payload,
        )
        .map_err(|e| e.to_string())?
    } else {
        fresh
    };
    if journal.local_history.last() != Some(&manifest.revision)
        && journal.local_history.len() >= MAX_LOCAL_HISTORY
    {
        return Err(
            "Automatic capture history is full; review and back up the profile before continuing"
                .into(),
        );
    }
    journal.pending_local_revision = Some(manifest.revision.clone());
    save(&root, &journal)?;
    learnharness_export::stage(&root, &manifest, &payload).map_err(|e| e.to_string())?;
    journal.last_local_revision = Some(manifest.revision.clone());
    journal.local_revisions.insert(manifest.revision.clone());
    if journal.local_history.last() != Some(&manifest.revision) {
        journal.local_history.push(manifest.revision);
    }
    journal.pending_local_revision = None;
    journal.last_activity = Some(now());
    save(&root, &journal)?;
    engine.automatic_activity(None, true);
    Ok(())
}

pub async fn tick(engine: &Arc<Engine>) -> Result<(), String> {
    let _guard = GATE.lock().await;
    tick_inner(engine).await
}

async fn tick_inner(engine: &Arc<Engine>) -> Result<(), String> {
    if !engine.automatic_sync() {
        return Ok(());
    }
    let root = root(engine).await?;
    let mut journal = load(&root)?;
    if let Some(revision) = journal.pending_local_revision.clone() {
        // A crash after staging but before the final journal write must not
        // classify our own capture as a remote revision or lose delivery.
        if learnharness_export::load(&root, &revision).is_ok() {
            journal.last_local_revision = Some(revision.clone());
            journal.local_revisions.insert(revision.clone());
            if journal.local_history.last() != Some(&revision) {
                if journal.local_history.len() >= MAX_LOCAL_HISTORY {
                    return Err("Automatic capture history is full; review and back up the profile before continuing".into());
                }
                journal.local_history.push(revision);
            }
            journal.pending_local_revision = None;
            journal.last_activity = Some(now());
            save(&root, &journal)?;
        } else {
            let state = tauri::async_runtime::spawn_blocking(|| super::managed::run("status"))
                .await
                .map_err(|_| "Managed status worker stopped".to_string())??;
            if matches!(state.as_str(), "saved" | "verified") {
                capture_inner(engine).await?;
                journal = load(&root)?;
            } else {
                return Err(
                    "A local capture was interrupted; it will retry after LearnHarness closes"
                        .into(),
                );
            }
        }
    }
    let staged = ordered_remote_revisions(
        &root,
        learnharness_export::list(&root).map_err(|e| e.to_string())?,
        &journal,
    )?;
    // Managed apply is exclusively locked by the supervisor. Active writers,
    // incomplete readback and recovery states are never modified here.
    if !staged.is_empty() {
        let state = tauri::async_runtime::spawn_blocking(|| super::managed::run("status"))
            .await
            .map_err(|_| "Managed status worker stopped".to_string())??;
        if matches!(state.as_str(), "saved" | "verified") && engine.automatic_sync() {
            if let Some(item) = staged.first() {
                let (manifest, payload) =
                    learnharness_export::load(&root, &item.revision).map_err(|e| e.to_string())?;
                let bundle = learnharness_export::bundle_value(&manifest, &payload)
                    .map_err(|e| e.to_string())?;
                let revision = manifest.revision;
                let result = tauri::async_runtime::spawn_blocking(move || {
                    super::managed::apply(revision, bundle)
                })
                .await
                .map_err(|_| "Managed apply worker stopped".to_string())?;
                match result {
                    Ok(value)
                        if value.get("applied").and_then(serde_json::Value::as_bool)
                            == Some(true) => {}
                    Err(error) if error.contains("already present in the managed profile") => {}
                    Ok(_) => {
                        return Err("Managed helper did not confirm the applied revision".into())
                    }
                    Err(error) => return Err(error),
                }
                journal.applied.insert(item.revision.clone());
                journal.last_applied_revision = Some(item.revision.clone());
                journal.last_activity = Some(now());
                save(&root, &journal)?;
                engine.automatic_activity(None, true);
                notify("A verified revision is ready for LearnHarness readback.");
                // Application readback is required before any further apply.
            }
        }
    }
    if let Some(revision) = journal.last_local_revision.clone() {
        let history = if journal.local_history.is_empty() {
            vec![revision]
        } else {
            journal.local_history.clone()
        };
        let status = engine.status().await.map_err(|e| e.to_string())?;
        let peers = status["transport"]["peers"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        for peer in peers {
            if !engine.automatic_sync() {
                break;
            }
            let Some(id) = peer["id"].as_str() else {
                continue;
            };
            if peer["connected"] != true {
                continue;
            }
            for revision in
                undelivered_history(&history, journal.delivered.get(id).map(String::as_str))
            {
                // The pinned certificate and trusted endpoint are checked by export_managed.
                let (manifest, payload) =
                    learnharness_export::load(&root, revision).map_err(|e| e.to_string())?;
                match engine.export_managed(id, manifest, payload, true).await {
                    Ok(_) => {
                        journal.delivered.insert(id.to_owned(), revision.clone());
                        journal.last_activity = Some(now());
                        save(&root, &journal)?;
                        engine.automatic_activity(None, true);
                        notify("A saved session reached a paired computer.");
                    }
                    Err(error) => {
                        engine.peer_error(id, format!("Automatic transfer will retry: {error}"));
                        break;
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::undelivered_history;

    #[test]
    fn reconnect_delivers_every_capture_after_last_receipt() {
        let history = vec!["first".into(), "second".into(), "third".into()];
        assert_eq!(undelivered_history(&history, Some("first")), &history[1..]);
        assert_eq!(undelivered_history(&history, None), &history[..]);
        assert_eq!(undelivered_history(&history, Some("third")), &history[3..]);
    }
}
