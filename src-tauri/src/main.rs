//! One desktop process owns discovery, identity, storage and QUIC. No sidecars.
mod automatic;
mod managed;
use harness_sync_native::{storage, Engine};
use serde::Deserialize;
use serde_json::Value;
use std::{path::PathBuf, sync::Arc, time::Duration};
use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    Emitter, Manager,
};
use tauri_plugin_updater::UpdaterExt;

// The exact 0.6.1 managed-profile apply path passed packaged A→B→A,
// application readback, active-writer refusal, and interrupted-apply recovery.
// Other LearnHarness versions and profile types remain unsupported.
const MANAGED_APPLY_QUALIFIED: bool = true;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Command {
    ManagedStatus,
    ManagedCompatibility,
    ManagedPrepare,
    ManagedUpgrade,
    ManagedRollback,
    ManagedLaunch,
    ManagedRecover,
    ManagedSnapshot,
    ManagedExport,
    ManagedApply,
    ManagedConflictPreview,
    ManagedResolveConflict,
    ManagedImport,
    Status,
    Settings,
    SaveSettings,
    OpenPairing,
    ClosePairing,
    RunSyncTest,
    RenamePeer,
    Invitation,
    StartPairing,
    PairingDecision,
    Revoke,
    Disconnect,
    InitializeSynthetic,
    SyntheticEdit,
    InspectRevision,
    InspectLearnharnessBackup,
    Export,
    Apply,
    Restore,
    ProductionExport,
    ProductionImport,
    Diagnostics,
    SetAutomaticSync,
    SetPeerEndpoint,
    SetAutostart,
    UpdateCheck,
    UpdateInstall,
}
impl Command {
    fn name(&self) -> &'static str {
        match self {
            Self::ManagedStatus => "managed_status",
            Self::ManagedCompatibility => "managed_compatibility",
            Self::ManagedPrepare => "managed_prepare",
            Self::ManagedUpgrade => "managed_upgrade",
            Self::ManagedRollback => "managed_rollback",
            Self::ManagedLaunch => "managed_launch",
            Self::ManagedRecover => "managed_recover",
            Self::ManagedSnapshot => "managed_snapshot",
            Self::ManagedExport => "managed_export",
            Self::ManagedApply => "managed_apply",
            Self::ManagedConflictPreview => "managed_conflict_preview",
            Self::ManagedResolveConflict => "managed_resolve_conflict",
            Self::ManagedImport => "managed_import",
            Self::Status => "status",
            Self::Settings => "settings",
            Self::SaveSettings => "save_settings",
            Self::OpenPairing => "open_pairing",
            Self::ClosePairing => "close_pairing",
            Self::RunSyncTest => "run_sync_test",
            Self::RenamePeer => "rename_peer",
            Self::Invitation => "invitation",
            Self::StartPairing => "start_pairing",
            Self::PairingDecision => "pairing_decision",
            Self::Revoke => "revoke",
            Self::Disconnect => "disconnect",
            Self::InitializeSynthetic => "initialize_synthetic",
            Self::SyntheticEdit => "synthetic_edit",
            Self::InspectRevision => "inspect_revision",
            Self::InspectLearnharnessBackup => "inspect_learnharness_backup",
            Self::Export => "export",
            Self::Apply => "apply",
            Self::Restore => "restore",
            Self::ProductionExport => "production_export",
            Self::ProductionImport => "production_import",
            Self::Diagnostics => "diagnostics",
            Self::SetAutomaticSync => "set_automatic_sync",
            Self::SetPeerEndpoint => "set_peer_endpoint",
            Self::SetAutostart => "set_autostart",
            Self::UpdateCheck => "update_check",
            Self::UpdateInstall => "update_install",
        }
    }
}
struct Desktop {
    engine: Arc<Engine>,
    smoke_report: Option<PathBuf>,
    tray_available: bool,
}

fn appimage_installable() -> bool {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let Some(path) = std::env::var_os("APPIMAGE").map(PathBuf::from) else {
        return false;
    };
    if !path.is_absolute() || path.extension().is_none_or(|value| value != "AppImage") {
        return false;
    }
    let Ok(file) = std::fs::symlink_metadata(&path) else {
        return false;
    };
    let Ok(parent) = path
        .parent()
        .ok_or(())
        .and_then(|path| std::fs::metadata(path).map_err(|_| ()))
    else {
        return false;
    };
    let uid = unsafe { libc::geteuid() };
    file.is_file()
        && !file.file_type().is_symlink()
        && file.uid() == uid
        && file.permissions().mode() & 0o200 != 0
        && parent.is_dir()
        && parent.uid() == uid
        && parent.permissions().mode() & 0o300 == 0o300
}

fn setup_tray(app: &mut tauri::App, engine: Arc<Engine>) -> anyhow::Result<()> {
    let open = MenuItemBuilder::with_id("open-sync", "Open LearnHarness Sync").build(app)?;
    let toggle = MenuItemBuilder::with_id(
        "toggle-sync",
        if engine.automatic_sync() {
            "Pause automatic sync"
        } else {
            "Resume automatic sync"
        },
    )
    .build(app)?;
    let quit = MenuItemBuilder::with_id("quit-sync", "Quit LearnHarness Sync").build(app)?;
    let menu = MenuBuilder::new(app)
        .items(&[&open, &toggle, &quit])
        .build()?;
    let toggle_item = toggle.clone();
    let mut tray = TrayIconBuilder::new()
        .menu(&menu)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "open-sync" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                }
            }
            "toggle-sync" => {
                let enabled = !engine.automatic_sync();
                let target = engine.clone();
                let item = toggle_item.clone();
                tauri::async_runtime::spawn(async move {
                    match target
                        .request("set_automatic_sync", serde_json::json!({"enabled":enabled}))
                        .await
                    {
                        Ok(_) => {
                            let _ = item.set_text(if enabled {
                                "Pause automatic sync"
                            } else {
                                "Resume automatic sync"
                            });
                        }
                        Err(error) => target.automatic_activity(Some(error.to_string()), false),
                    }
                });
            }
            "quit-sync" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
#[tauri::command]
async fn engine_request(
    app: tauri::AppHandle,
    state: tauri::State<'_, Desktop>,
    command: Command,
    args: Value,
) -> Result<Value, String> {
    dispatch_engine_request(app, state.engine.clone(), command, args).await
}

async fn dispatch_engine_request(
    app: tauri::AppHandle,
    engine: Arc<Engine>,
    command: Command,
    args: Value,
) -> Result<Value, String> {
    if matches!(command, Command::UpdateCheck | Command::UpdateInstall) {
        let installable = appimage_installable();
        let current_version = app.package_info().version.to_string();
        if matches!(command, Command::UpdateInstall) {
            if args.get("confirmed") != Some(&Value::Bool(true)) {
                return Err("Confirm installing the signed application update".into());
            }
            if !installable {
                return Err("Install this update through your package manager".into());
            }
            let state = tauri::async_runtime::spawn_blocking(|| managed::run("status"))
                .await
                .map_err(|_| "Managed session status worker stopped unexpectedly")??;
            if matches!(state.as_str(), "active" | "recovery" | "awaiting-readback") {
                return Err(
                    "Finish or recover the managed LearnHarness session before updating".into(),
                );
            }
        }
        let update = app
            .updater()
            .map_err(|e| e.to_string())?
            .check()
            .await
            .map_err(|e| e.to_string())?;
        let Some(update) = update else {
            return Ok(serde_json::json!({
                "available":false,
                "current_version":current_version,
                "installable":installable,
                "method":if installable {"appimage"} else {"package_manager"},
                "message":"This application is up to date.",
            }));
        };
        if matches!(command, Command::UpdateCheck) {
            return Ok(serde_json::json!({
                "available":true,
                "current_version":current_version,
                "version":update.version,
                "installable":installable,
                "method":if installable {"appimage"} else {"package_manager"},
                "message":if installable {
                    "A signed AppImage update is available."
                } else {
                    "A signed update is available. Install it through your package manager."
                },
            }));
        }
        let expected = args
            .get("version")
            .and_then(Value::as_str)
            .ok_or("Check the available update before installing")?;
        if update.version != expected {
            return Err("The available update changed; check again before installing".into());
        }
        update
            .download_and_install(|_, _| {}, || {})
            .await
            .map_err(|e| e.to_string())?;
        return Ok(serde_json::json!({
            "installed":true,
            "version":update.version,
            "restart_required":true,
        }));
    }
    if matches!(command, Command::SetAutostart) {
        let enabled = args
            .get("enabled")
            .and_then(Value::as_bool)
            .ok_or("Choose whether to start Sync at login")?;
        return automatic::set_autostart(enabled).map(|_| serde_json::json!({"enabled":enabled}));
    }
    if matches!(command, Command::Status | Command::Diagnostics) {
        let mut status = engine.status().await.map_err(|e| e.to_string())?;
        automatic::enrich_status(&engine, &mut status).await;
        return Ok(status);
    }
    if let Some(op) = command.name().strip_prefix("managed_") {
        if matches!(op, "compatibility" | "prepare") {
            return tauri::async_runtime::spawn_blocking(move || {
                let data = harness_sync_native::compatibility::data_from_env()
                    .map_err(|error| error.to_string())?;
                if op == "prepare" {
                    harness_sync_native::compatibility::ensure_selected(&data)
                        .map_err(|error| error.to_string())?;
                    harness_sync_native::compatibility::prepare_latest(&data)
                        .map_err(|error| error.to_string())?;
                }
                harness_sync_native::compatibility::status(&data).map_err(|error| error.to_string())
            })
            .await
            .map_err(|_| "Compatibility task stopped unexpectedly.")?;
        }
        if op == "upgrade" {
            if args.get("confirmed") != Some(&Value::Bool(true)) {
                return Err("Confirm the local qualified managed profile upgrade.".into());
            }
            return tauri::async_runtime::spawn_blocking(managed::upgrade_to_latest)
                .await
                .map_err(|_| "Managed upgrade stopped unexpectedly.")?;
        }
        if op == "rollback" {
            if args.get("confirmed") != Some(&Value::Bool(true)) {
                return Err("Confirm returning to the retained previous managed profile.".into());
            }
            return tauri::async_runtime::spawn_blocking(managed::rollback_to_previous)
                .await
                .map_err(|_| "Managed rollback stopped unexpectedly.")?;
        }
        if op == "launch" {
            if engine.automatic_sync() {
                if let Err(error) = automatic::tick(&engine).await {
                    engine.automatic_activity(Some(error.clone()), false);
                    return Err(format!("Pending synchronization needs attention before LearnHarness opens: {error}"));
                }
            }
            let result = tauri::async_runtime::spawn_blocking(|| managed::run("launch"))
                .await
                .map_err(|_| "Managed session stopped unexpectedly.")??;
            if engine.automatic_sync() && matches!(result.as_str(), "saved" | "verified") {
                if let Err(error) = automatic::capture(&engine).await {
                    engine.automatic_activity(Some(error), false);
                }
            }
            return Ok(Value::String(result));
        }
        if op == "export" {
            if args.get("consent") != Some(&Value::Bool(true)) {
                return Err(
                    "Confirm before sending real conversation data to the paired device.".into(),
                );
            }
            let peer = args
                .get("device")
                .and_then(Value::as_str)
                .ok_or("Choose a paired device")?
                .to_owned();
            let (manifest, payload) =
                tauri::async_runtime::spawn_blocking(|| managed::capture_for_export(true))
                    .await
                    .map_err(|_| "Managed export helper stopped unexpectedly.")??;
            return engine
                .export_managed(&peer, manifest, payload, true)
                .await
                .map_err(|e| e.to_string());
        }
        if op == "snapshot" {
            return tauri::async_runtime::spawn_blocking(managed::snapshot)
                .await
                .map_err(|_| "Managed snapshot helper stopped unexpectedly.")?;
        }
        if op == "apply" {
            if !MANAGED_APPLY_QUALIFIED {
                return Err("Applying received LearnHarness data is unavailable in this build. The verified copy remains quarantined.".into());
            }
            if args.get("confirmed") != Some(&Value::Bool(true)) {
                return Err("Confirm applying this quarantined LearnHarness revision to the managed profile.".into());
            }
            let revision = args
                .get("revision")
                .and_then(Value::as_str)
                .ok_or("Choose a quarantined LearnHarness revision")?
                .to_owned();
            let (manifest, payload) = engine
                .staged_managed(&revision)
                .await
                .map_err(|e| e.to_string())?;
            let bundle =
                harness_sync_native::learnharness_export::bundle_value(&manifest, &payload)
                    .map_err(|e| e.to_string())?;
            let result = tauri::async_runtime::spawn_blocking(move || {
                managed::apply(manifest.revision, bundle)
            })
            .await
            .map_err(|_| "Managed apply helper stopped unexpectedly.")??;
            automatic::mark_applied(&engine, &revision).await?;
            return Ok(result);
        }
        if op == "conflict_preview" || op == "resolve_conflict" {
            let revision = args
                .get("revision")
                .and_then(Value::as_str)
                .ok_or("Choose a quarantined LearnHarness revision")?
                .to_owned();
            let (manifest, incoming) = engine
                .staged_managed(&revision)
                .await
                .map_err(|e| e.to_string())?;
            let before = tauri::async_runtime::spawn_blocking(managed::snapshot)
                .await
                .map_err(|_| "Managed snapshot worker stopped unexpectedly.")??;
            let (current_manifest, current) =
                tauri::async_runtime::spawn_blocking(|| managed::capture_for_export(true))
                    .await
                    .map_err(|_| "Managed conflict preview worker stopped unexpectedly.")??;
            let after = tauri::async_runtime::spawn_blocking(managed::snapshot)
                .await
                .map_err(|_| "Managed snapshot worker stopped unexpectedly.")??;
            if before["digest"] != after["digest"]
                || before["format"] != manifest.format
                || current_manifest.format != manifest.format
            {
                return Err("The managed profile changed during conflict review, or uses another LearnHarness version".into());
            }
            let generation_digest = after["digest"]
                .as_str()
                .ok_or("Managed generation digest is unavailable")?;
            let conflicts = harness_sync_native::managed_profile::conflict_paths_for_manifest(
                &current, &incoming, &manifest,
            )
            .map_err(|e| e.to_string())?;
            if op == "conflict_preview" {
                let rows: Vec<_> = conflicts
                    .iter()
                    .map(|path| {
                        let deletion = manifest.deletions.iter().any(|item| item.path == *path);
                        serde_json::json!({
                            "path": path,
                            "local": "present",
                            "incoming": if deletion { "deleted" } else { "present" },
                            "deletion": deletion,
                        })
                    })
                    .collect();
                return Ok(
                    serde_json::json!({"revision":revision,"current_revision":current_manifest.revision,"current_generation_digest":generation_digest,"conflicts":rows}),
                );
            }
            if args.get("confirmed") != Some(&Value::Bool(true)) {
                return Err("Confirm the selected conflict choices before applying them.".into());
            }
            let expected = args
                .get("current_revision")
                .and_then(Value::as_str)
                .ok_or("Review the current profile before resolving conflicts")?;
            let expected_generation = args
                .get("current_generation_digest")
                .and_then(Value::as_str)
                .ok_or("Review the managed generation before resolving conflicts")?;
            if expected != current_manifest.revision {
                return Err("The managed profile changed since the conflict preview; review the conflict again".into());
            }
            if expected_generation != generation_digest {
                return Err("The managed generation changed since the conflict preview; review the conflict again".into());
            }
            let rows = args
                .get("resolutions")
                .and_then(Value::as_array)
                .ok_or("Choose how to resolve every conflicting record")?;
            if rows.len() != conflicts.len() {
                return Err("Choose how to resolve every conflicting record".into());
            }
            let mut resolutions = std::collections::BTreeMap::new();
            for row in rows {
                let path = row
                    .get("path")
                    .and_then(Value::as_str)
                    .ok_or("Invalid conflict path")?;
                let choice = row
                    .get("choice")
                    .and_then(Value::as_str)
                    .ok_or("Invalid conflict choice")?;
                if !matches!(choice, "local" | "incoming")
                    || conflicts
                        .binary_search_by(|item| item.as_str().cmp(path))
                        .is_err()
                    || resolutions
                        .insert(path.to_owned(), choice.to_owned())
                        .is_some()
                {
                    return Err("Invalid or repeated conflict choice".into());
                }
            }
            let bundle =
                harness_sync_native::learnharness_export::bundle_value(&manifest, &incoming)
                    .map_err(|e| e.to_string())?;
            let expected = expected.to_owned();
            let expected_generation = expected_generation.to_owned();
            let result = tauri::async_runtime::spawn_blocking(move || {
                managed::apply_resolved(
                    revision.clone(),
                    bundle,
                    expected,
                    expected_generation,
                    resolutions,
                )
            })
            .await
            .map_err(|_| "Managed conflict resolution worker stopped unexpectedly.")??;
            automatic::mark_applied(&engine, &manifest.revision).await?;
            return Ok(result);
        }
        if op == "import" {
            if args.get("confirmed") != Some(&Value::Bool(true)) {
                return Err("Confirm importing supported data from the selected read-only LearnHarness backup.".into());
            }
            let path = args
                .get("path")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty() && value.len() <= 4096)
                .ok_or("Choose a read-only LearnHarness backup")?
                .to_owned();
            let source_format = args
                .get("source_format")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let result = tauri::async_runtime::spawn_blocking(move || {
                let selected = harness_sync_native::compatibility::detect_from_env()
                    .map_err(|error| error.to_string())?;
                let destination = selected.build.wire_format;
                let source = source_format.as_deref().unwrap_or(&destination);
                if source == "learnharness-0.6.1-disposable-v1" && selected.build.version != "0.7.0"
                {
                    return Err(
                        "The 0.6.1 snapshot migration is qualified only for a 0.7.0 destination."
                            .into(),
                    );
                }
                let (manifest, payload) =
                    harness_sync_native::backup_inspection::import_bundle_from_format(
                        std::path::Path::new(&path),
                        source,
                        &destination,
                    )
                    .map_err(|error| error.to_string())?;
                let bundle =
                    harness_sync_native::learnharness_export::bundle_value(&manifest, &payload)
                        .map_err(|error| error.to_string())?;
                managed::import(manifest.revision, bundle)
            })
            .await
            .map_err(|_| "Managed import worker stopped unexpectedly.")??;
            return Ok(result);
        }
        if op == "recover" && args.get("confirmed") != Some(&Value::Bool(true)) {
            return Err(
                "Confirm recovery to retain the interrupted session and resume the last saved one."
                    .into(),
            );
        }
        return tauri::async_runtime::spawn_blocking(move || managed::run(op))
            .await
            .map_err(|_| "Managed supervisor stopped unexpectedly.")?
            .map(Value::String);
    }
    engine
        .request(command.name(), args)
        .await
        .map_err(|e| e.to_string())
}

#[cfg(feature = "managed-acceptance")]
fn managed_acceptance_console(engine: Arc<Engine>, app: tauri::AppHandle) {
    use std::io::{BufRead, Write};
    println!("ACCEPTANCE_READY");
    let _ = std::io::stdout().flush();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.len() > 128 * 1024 {
            println!("ACCEPTANCE_ERROR command line exceeds limit");
            let _ = std::io::stdout().flush();
            continue;
        }
        let request: Value = match serde_json::from_str(&line) {
            Ok(value) => value,
            Err(_) => {
                println!("ACCEPTANCE_ERROR malformed request");
                let _ = std::io::stdout().flush();
                continue;
            }
        };
        if request.get("command").and_then(Value::as_str) == Some("__shutdown") {
            println!("ACCEPTANCE_RESULT {{\"ok\":true}}");
            let _ = std::io::stdout().flush();
            engine.shutdown();
            app.exit(0);
            return;
        }
        if request.get("command").and_then(Value::as_str) == Some("__managed_capture_for_test") {
            let captured =
                tauri::async_runtime::block_on(tauri::async_runtime::spawn_blocking(|| {
                    let (manifest, payload) = managed::capture_for_export(true)?;
                    harness_sync_native::learnharness_export::bundle_value(&manifest, &payload)
                        .map_err(|error| error.to_string())
                }));
            match captured {
                Ok(Ok(value)) => println!("ACCEPTANCE_RESULT {{\"ok\":true,\"result\":{}}}", value),
                Ok(Err(error)) => println!(
                    "ACCEPTANCE_RESULT {{\"ok\":false,\"error\":{}}}",
                    serde_json::to_string(&error).unwrap()
                ),
                Err(_) => println!(
                    "ACCEPTANCE_RESULT {{\"ok\":false,\"error\":\"capture worker stopped\"}}"
                ),
            }
            let _ = std::io::stdout().flush();
            continue;
        }
        if request.get("command").and_then(Value::as_str) == Some("__qa_populate_profile")
            || request.get("command").and_then(Value::as_str) == Some("__qa_extend_profile")
        {
            let command = request
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let work = tauri::async_runtime::spawn_blocking(move || {
                if command == "__qa_populate_profile" {
                    managed::populate_disposable_real_app_profile()
                } else {
                    managed::extend_disposable_real_app_profile()
                }
            });
            match tauri::async_runtime::block_on(work) {
                Ok(Ok(report)) => println!(
                    "ACCEPTANCE_RESULT {{\"ok\":true,\"result\":{}}}",
                    serde_json::to_string(&report).unwrap()
                ),
                Ok(Err(error)) => println!(
                    "ACCEPTANCE_RESULT {{\"ok\":false,\"error\":{}}}",
                    serde_json::to_string(&error).unwrap()
                ),
                Err(_) => println!(
                    "ACCEPTANCE_RESULT {{\"ok\":false,\"error\":\"test session stopped\"}}"
                ),
            }
            let _ = std::io::stdout().flush();
            continue;
        }
        let Some(command) = request
            .get("command")
            .and_then(Value::as_str)
            .and_then(|name| {
                serde_json::from_value::<Command>(Value::String(name.to_owned())).ok()
            })
        else {
            println!("ACCEPTANCE_ERROR unknown command");
            let _ = std::io::stdout().flush();
            continue;
        };
        let args = request
            .get("args")
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}));
        let result = tauri::async_runtime::block_on(dispatch_engine_request(
            app.clone(),
            engine.clone(),
            command,
            args,
        ));
        match result {
            Ok(value) => println!("ACCEPTANCE_RESULT {{\"ok\":true,\"result\":{}}}", value),
            Err(error) => println!(
                "ACCEPTANCE_RESULT {{\"ok\":false,\"error\":{}}}",
                serde_json::to_string(&error)
                    .unwrap_or_else(|_| "\"error encoding refusal\"".into())
            ),
        }
        let _ = std::io::stdout().flush();
    }
    engine.shutdown();
    app.exit(0);
}
#[tauri::command]
async fn smoke_report(
    app: tauri::AppHandle,
    state: tauri::State<'_, Desktop>,
    report: Value,
) -> Result<(), String> {
    let path = state
        .smoke_report
        .as_ref()
        .ok_or("Smoke reporting is disabled")?;
    let b = serde_json::to_vec(&report).map_err(|e| e.to_string())?;
    if b.len() > 16384 {
        return Err("Smoke report exceeds limit".into());
    }
    storage::atomic(path, &b).map_err(|e| e.to_string())?;
    println!("NATIVE_SMOKE_REPORT={}", path.display());
    state.engine.shutdown();
    app.exit(if report["ok"] == true { 0 } else { 1 });
    Ok(())
}
fn main() {
    #[cfg(target_os = "linux")]
    if std::env::args().nth(1).as_deref() == Some("--managed-window-controller") {
        std::process::exit(managed::window_controller());
    }
    let bridge_args: Vec<String> = std::env::args().collect();
    #[cfg(debug_assertions)]
    let interrupt_probe = bridge_args.len() == 3
        && bridge_args[1] == "--managed-bridge-stdio"
        && bridge_args[2] == "--test-pause-before-read";
    #[cfg(not(debug_assertions))]
    let interrupt_probe = false;
    if (bridge_args.len() == 2 && bridge_args[1] == "--managed-bridge-stdio") || interrupt_probe {
        if interrupt_probe {
            std::thread::sleep(Duration::from_secs(8));
        }
        let stdin = std::io::stdin();
        let stdout = std::io::stdout();
        let mut input = stdin.lock();
        let mut output = stdout.lock();
        let result = harness_sync_native::managed_bridge::Server::serve_stdio_once(
            &mut input,
            &mut output,
            |operation| match operation {
                harness_sync_native::managed_bridge::Operation::Snapshot => {
                    let vault = std::path::Path::new("/capture");
                    anyhow::ensure!(
                        std::fs::read(vault.join("active"))? == b"bridge\n",
                        "Managed capture is not active"
                    );
                    let generation = vault.join("generation");
                    anyhow::ensure!(generation.is_dir(), "Managed generation is unavailable");
                    let path = generation.join("config/LearnHarness/data");
                    let format = std::env::var("LEARNHARNESS_SYNC_PROFILE_FORMAT")?;
                    harness_sync_native::managed_profile::Tree::snapshot_summary_for_format(
                        &path, &format,
                    )
                }
                harness_sync_native::managed_bridge::Operation::Capture { consent: true } => {
                    let vault = std::path::Path::new("/capture");
                    anyhow::ensure!(
                        std::fs::read(vault.join("active"))? == b"bridge\n",
                        "Managed capture is not active"
                    );
                    let generation = vault.join("generation");
                    anyhow::ensure!(generation.is_dir(), "Managed generation is unavailable");
                    let format = std::env::var("LEARNHARNESS_SYNC_PROFILE_FORMAT")?;
                    harness_sync_native::managed_profile::Tree::export_bundle_for_format(
                        &generation.join("config/LearnHarness/data"),
                        &format,
                    )
                }
                harness_sync_native::managed_bridge::Operation::PrepareApply {
                    head,
                    bundle,
                    consent: true,
                } => {
                    let vault = std::path::Path::new("/vault");
                    anyhow::ensure!(
                        std::fs::read(vault.join("active"))? == b"apply\n",
                        "Managed apply is not exclusively active"
                    );
                    let (manifest, payload) =
                        harness_sync_native::learnharness_export::parse_bundle(&bundle)?;
                    anyhow::ensure!(
                        manifest.revision == head,
                        "Apply revision does not match its verified content"
                    );
                    let applied = harness_sync_native::managed_profile::apply_incoming(
                        vault, &manifest, &payload,
                    )?;
                    #[cfg(feature = "managed-acceptance")]
                    if std::env::var("LEARNHARNESS_SYNC_ACCEPTANCE_FAILPOINT").as_deref()
                        == Ok("pause-after-apply-switch")
                    {
                        eprintln!("ACCEPTANCE_FAILPOINT=apply-switched");
                        std::thread::sleep(Duration::from_secs(300));
                    }
                    Ok(applied)
                }
                harness_sync_native::managed_bridge::Operation::PrepareResolvedApply {
                    head,
                    bundle,
                    expected_current_revision,
                    expected_generation_digest,
                    resolutions,
                    consent: true,
                } => {
                    let vault = std::path::Path::new("/vault");
                    anyhow::ensure!(
                        std::fs::read(vault.join("active"))? == b"apply\n",
                        "Managed apply is not exclusively active"
                    );
                    let (manifest, payload) =
                        harness_sync_native::learnharness_export::parse_bundle(&bundle)?;
                    anyhow::ensure!(
                        manifest.revision == head,
                        "Apply revision does not match its verified content"
                    );
                    harness_sync_native::managed_profile::apply_incoming_with_resolutions(
                        vault,
                        &manifest,
                        &payload,
                        &resolutions,
                        Some(&expected_current_revision),
                        Some(&expected_generation_digest),
                    )
                }
                harness_sync_native::managed_bridge::Operation::PrepareImport {
                    head,
                    bundle,
                    consent: true,
                } => {
                    let vault = std::path::Path::new("/vault");
                    anyhow::ensure!(
                        std::fs::read(vault.join("active"))? == b"apply\n",
                        "Managed import is not exclusively active"
                    );
                    let (manifest, payload) =
                        harness_sync_native::learnharness_export::parse_bundle(&bundle)?;
                    anyhow::ensure!(
                        manifest.revision == head,
                        "Import revision does not match its verified content"
                    );
                    harness_sync_native::managed_profile::apply_initial_import(
                        vault, &manifest, &payload,
                    )
                }
                harness_sync_native::managed_bridge::Operation::ConfirmReadback => {
                    let vault = std::path::Path::new("/vault");
                    anyhow::ensure!(
                        std::fs::read(vault.join("active"))? == b"confirm\n",
                        "Managed application readback is not exclusively active"
                    );
                    harness_sync_native::managed_profile::confirm_pending_readback(vault)
                }
                harness_sync_native::managed_bridge::Operation::Recover => {
                    harness_sync_native::managed_profile::recover_transaction(std::path::Path::new(
                        "/vault",
                    ))
                }
                operation => Ok(serde_json::json!({
                    "error": format!("Operation {operation:?} is not enabled in the managed bridge")
                })),
            },
        );
        if let Err(error) = result {
            eprintln!("Managed bridge refused: {error:#}");
            std::process::exit(1);
        }
        return;
    }
    // Conservative WebKit rendering avoids the reproducible DMA-BUF protocol
    // failure on the target Linux/Wayland desktop. This changes this process
    // only, before GTK or worker threads start, and respects explicit overrides.
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }

    if let Some(arg) = std::env::args().nth(1) {
        let op = match arg.as_str() {
            "--managed-status" => Some("status"),
            "--managed-launch" => Some("launch"),
            "--managed-recover-confirmed" => Some("recover"),
            _ => None,
        };
        if let Some(op) = op {
            match managed::run(op) {
                Ok(state) => println!("{state}"),
                Err(err) => {
                    eprintln!("{err}");
                    std::process::exit(1);
                }
            }
            return;
        }
    }
    if std::env::args().nth(1).as_deref() == Some("--managed-snapshot") {
        match managed::snapshot() {
            Ok(value) => println!("{value}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }
    #[cfg(all(debug_assertions, target_os = "linux", target_arch = "x86_64"))]
    if std::env::args().nth(1).as_deref() == Some("--managed-populate-real-app-test") {
        match managed::populate_disposable_real_app_profile() {
            Ok(report) => println!("{report}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }
    #[cfg(all(debug_assertions, target_os = "linux", target_arch = "x86_64"))]
    if std::env::args().nth(1).as_deref() == Some("--managed-snapshot-interruption-test") {
        match managed::request_interruption_test() {
            Ok(_) => std::process::exit(2),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
    }
    // This diagnostic exists only in debug builds so the cross-UID acceptance
    // test can prove the helper rejects an otherwise well-formed request.
    #[cfg(debug_assertions)]
    if std::env::args().nth(1).as_deref() == Some("--managed-bridge-unauthorized-test") {
        match managed::request(harness_sync_native::managed_bridge::Operation::Status) {
            Ok(value) if value["error"].as_str().is_some() => {
                println!("{}", value["error"].as_str().unwrap());
            }
            Ok(_) => std::process::exit(2),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }
    let run_smoke = std::env::args().any(|s| s == "--smoke-test");
    let inspect_smoke_backup = std::env::args().any(|s| s == "--smoke-backup");
    let inspect_managed_snapshot = std::env::args().any(|s| s == "--smoke-managed-snapshot");
    let visual = std::env::args().any(|s| s == "--visual-test");
    let background = std::env::args().any(|s| s == "--background");
    let acceptance_peer = std::env::args().any(|s| s == "--managed-acceptance-peer");
    #[cfg(not(feature = "managed-acceptance"))]
    if acceptance_peer {
        eprintln!("This test-only peer console is absent from production builds.");
        std::process::exit(64);
    }
    #[cfg(feature = "managed-acceptance")]
    if acceptance_peer && std::env::var("LEARNHARNESS_SYNC_ACCEPTANCE").as_deref() != Ok("1") {
        eprintln!("The test-only peer console requires explicit acceptance mode.");
        std::process::exit(64);
    }
    let smoke = run_smoke || visual;
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![engine_request, smoke_report])
        .setup(move |app| {
            let root = if smoke {
                let p = std::env::temp_dir()
                    .join(format!("harnesssync-native-smoke-{}", storage::nonce()?));
                storage::private_dir(&p)?;
                p
            } else if let Some(path) = std::env::var_os("HARNESS_SYNC_TEST_PROFILE") {
                // This profile holds ONLY engine-generated invented fixtures; it is never adopted as application data.
                PathBuf::from(path)
            } else {
                // Keep the established native store across the bundle identifier change.
                app.path()
                    .data_dir()?
                    .join("community.harnesssync.desktop/native-v2")
            };
            let name = if smoke {
                "Native smoke test".into()
            } else {
                std::env::var("HOSTNAME")
                    .ok()
                    .or_else(|| std::fs::read_to_string("/etc/hostname").ok())
                    .map(|name| name.trim().to_string())
                    .filter(|name| {
                        !name.is_empty() && name.len() <= 80 && !name.chars().any(char::is_control)
                    })
                    .unwrap_or_else(|| "Linux computer".into())
            };
            let engine = tauri::async_runtime::block_on(Engine::start(
                root.clone(),
                name,
                "0.0.0.0:0".parse()?,
                !smoke,
            ))?;
            if visual {
                if let Some(window) = app.get_webview_window("main") {
                    window.set_title("LearnHarness Sync - isolated visual check")?;
                }
            }
            let tray_available = if smoke {
                false
            } else {
                match setup_tray(app, engine.clone()) {
                    Ok(()) => true,
                    Err(error) => {
                        engine.diagnostic(&format!("Tray unavailable: {error}"));
                        false
                    }
                }
            };
            if background && tray_available {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            let status_engine = engine.clone();
            let handle = app.handle().clone();
            app.manage(Desktop {
                engine,
                smoke_report: smoke.then(|| root.join("smoke-report.json")),
                tray_available,
            });
            #[cfg(feature = "managed-acceptance")]
            if acceptance_peer {
                let console_engine = status_engine.clone();
                let console_app = handle.clone();
                std::thread::spawn(move || managed_acceptance_console(console_engine, console_app));
            }
            tauri::async_runtime::spawn(async move {
                let mut count = 0u8;
                loop {
                    if count == 0 && status_engine.automatic_sync() {
                        if let Err(error) = automatic::tick(&status_engine).await {
                            status_engine.automatic_activity(Some(error), false);
                        }
                    }
                    if let Ok(mut status) = status_engine.status().await {
                        automatic::enrich_status(&status_engine, &mut status).await;
                        let _ = handle.emit("engine-status", status);
                    }
                    count = (count + 1) % 5;
                    std::thread::yield_now();
                    tauri::async_runtime::spawn_blocking(|| {
                        std::thread::sleep(Duration::from_secs(2))
                    })
                    .await
                    .ok();
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if let Some(state) = window.app_handle().try_state::<Desktop>() {
                    if state.tray_available && state.engine.automatic_sync() {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
            }
        })
        .on_page_load(move |webview, payload| {
            if run_smoke && matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                let script = include_str!("smoke.js");
                let mut prelude = String::new();
                if inspect_smoke_backup {
                    prelude.push_str("window.__CHECK_TEST_BACKUP__ = true;\n");
                }
                if inspect_managed_snapshot {
                    prelude.push_str("window.__CHECK_MANAGED_SNAPSHOT__ = true;\n");
                }
                let _ = webview.eval(format!("{prelude}{script}"));
            }
        })
        .build(tauri::generate_context!())
        .expect("LearnHarness Sync could not start");
    app.run(|handle, event| {
        if let tauri::RunEvent::Exit = event {
            if let Some(s) = handle.try_state::<Desktop>() {
                s.engine.shutdown();
            }
        }
    });
}
