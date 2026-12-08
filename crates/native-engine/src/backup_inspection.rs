//! Local read-only schema inspection. No engine store, peer, launcher or apply capability.
use anyhow::{ensure, Context, Result};
use harness_sync_core::{
    learnharness_061, learnharness_070, Payload, MAX_FILE, MAX_FILES, MAX_TOTAL,
};
use rustix::fs::{openat2, Dir, FileType, Mode, OFlags, ResolveFlags, CWD};
use serde_json::{json, Value};
use std::{
    fs::File,
    io::Read,
    os::unix::{fs::MetadataExt, io::AsRawFd},
    path::{Component, Path},
};

const LIMIT: usize = 16 * 1024 * 1024;
const DIR: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::CLOEXEC);
const SAFE: ResolveFlags = ResolveFlags::BENEATH
    .union(ResolveFlags::NO_SYMLINKS)
    .union(ResolveFlags::NO_XDEV);

fn readonly_snapshot(file: &File) -> Result<()> {
    let mut flags = 0u64;
    // linux/btrfs.h: BTRFS_IOC_SUBVOL_GETFLAGS writes one u64 to the supplied address.
    let result = unsafe { libc::ioctl(file.as_raw_fd(), libc::_IOR::<u64>(0x94, 25), &mut flags) };
    ensure!(
        file.metadata()?.ino() == 256 && result == 0 && flags & 2 != 0,
        "Choose the root of a read-only Btrfs backup. A writable profile cannot be inspected."
    );
    Ok(())
}

fn child(parent: &File, name: &str, flags: OFlags) -> Result<File> {
    let file = File::from(openat2(
        parent,
        name,
        flags | OFlags::CLOEXEC,
        Mode::empty(),
        SAFE,
    )?);
    ensure!(
        file.metadata()?.dev() == parent.metadata()?.dev(),
        "Nested subvolume refused"
    );
    Ok(file)
}

fn read_supported_records(path: &Path, limit: usize) -> Result<Payload> {
    ensure!(
        path.is_absolute() && !path.components().any(|c| c == Component::ParentDir),
        "Enter an absolute backup path without parent traversal"
    );
    let snapshot = File::from(
        openat2(CWD, path, DIR, Mode::empty(), ResolveFlags::NO_SYMLINKS)
            .context("Cannot open the backup root")?,
    );
    readonly_snapshot(&snapshot)?;
    let mut data = None;
    for layout in [
        "data",
        "LearnHarness/data",
        "config/LearnHarness/data",
        ".config/LearnHarness/data",
    ] {
        match openat2(&snapshot, layout, DIR, Mode::empty(), SAFE) {
            Ok(fd) => {
                let dir = File::from(fd);
                ensure!(
                    dir.metadata()?.dev() == snapshot.metadata()?.dev(),
                    "Nested data subvolume refused"
                );
                ensure!(
                    data.replace(dir).is_none(),
                    "Multiple LearnHarness data directories found"
                );
            }
            Err(rustix::io::Errno::NOENT) => (),
            Err(_) => anyhow::bail!("Unsafe or unreadable data directory"),
        }
    }
    let data = data.context("No supported LearnHarness data directory in this backup")?;
    let mut records = Payload::new();
    let mut total = 0;
    for entry in Dir::read_from(&data)? {
        let entry = entry?;
        let name = entry.file_name().to_str()?;
        match name {
            "." | ".." => continue,
            "settings.json" => {
                let metadata = child(&data, name, OFlags::PATH)?.metadata()?;
                ensure!(
                    metadata.is_file() && metadata.nlink() == 1,
                    "Unsafe local settings file"
                );
                continue;
            }
            "chats" | "graph" | "jobs" | "plugins" => (),
            _ => anyhow::bail!("Backup contains unsupported durable data"),
        }
        let dir = child(&data, name, DIR)?;
        for record in Dir::read_from(&dir)? {
            let record = record?;
            let filename = record.file_name().to_str()?;
            if matches!(filename, "." | "..") {
                continue;
            }
            let key = format!("{name}/{filename}");
            ensure!(
                record.file_type() == FileType::RegularFile
                    && learnharness_061::supported_path(&key),
                "Unsupported record, attachment or link"
            );
            ensure!(
                records.len() < MAX_FILES,
                "Backup inventory exceeds inspection limit"
            );
            let file = child(&dir, filename, OFlags::RDONLY | OFlags::NONBLOCK)?;
            let meta = file.metadata()?;
            let remaining = limit - total;
            ensure!(
                meta.is_file()
                    && meta.nlink() == 1
                    && meta.len() <= remaining as u64
                    && meta.len() <= MAX_FILE as u64,
                "Invalid record or profile size limit exceeded"
            );
            let mut bytes = Vec::new();
            file.take(remaining as u64 + 1).read_to_end(&mut bytes)?;
            ensure!(
                bytes.len() as u64 == meta.len(),
                "Record changed during inspection"
            );
            total += bytes.len();
            records.insert(key, bytes);
        }
    }
    readonly_snapshot(&snapshot)?;
    Ok(records)
}

pub fn import_bundle(
    path: &Path,
    format: &str,
) -> Result<(crate::learnharness_export::ExportManifest, Payload)> {
    import_bundle_from_format(path, format, format)
}

/// A qualified 0.6.1 snapshot can seed an empty 0.7.0 vault only when every
/// record is accepted by both strict schemas. Bytes are preserved exactly;
/// the destination transaction supplies its own backup and readback gate.
pub fn import_bundle_from_format(
    path: &Path,
    source_format: &str,
    destination_format: &str,
) -> Result<(crate::learnharness_export::ExportManifest, Payload)> {
    ensure!(
        source_format == destination_format
            || (source_format == learnharness_061::FORMAT
                && destination_format == learnharness_070::FORMAT),
        "Only a qualified 0.6.1 to 0.7.0 migration is supported"
    );
    let records = read_supported_records(path, MAX_TOTAL)?;
    crate::learnharness_export::validate_payload_for_format(source_format, &records)?;
    crate::learnharness_export::validate_payload_for_format(destination_format, &records)?;
    let manifest = crate::learnharness_export::ExportManifest::from_payload_for_format(
        &records,
        destination_format,
    )?;
    Ok((manifest, records))
}

pub fn inspect(path: &Path) -> Result<Value> {
    let records = read_supported_records(path, LIMIT)?;
    learnharness_061::validate(&records).map_err(anyhow::Error::msg)?;
    let rows = |name: &str| {
        records
            .get(name)
            .map_or(0, |bytes| bytes.iter().filter(|&&b| b == b'\n').count())
    };
    Ok(json!({
        "sessions": records.keys().filter(|p| p.starts_with("chats/")).count(),
        "propositions": rows("graph/nodes.jsonl"),
        "chains": rows("graph/chains.jsonl")
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use harness_sync_core::learnharness_070;
    use std::{fs, process::Command};

    #[test]
    fn import_reads_only_an_immutable_supported_backup() -> Result<()> {
        let target = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()?;
        let temporary = tempfile::Builder::new()
            .prefix("learnharness-import-test-")
            .tempdir_in(target)?;
        let source = temporary.path().join("source");
        if !Command::new("btrfs")
            .args(["subvolume", "create"])
            .arg(&source)
            .output()?
            .status
            .success()
        {
            eprintln!("Btrfs unavailable; immutable import fixture skipped");
            return Ok(()); // Btrfs is unavailable in this test environment.
        }
        let data = source.join("config/LearnHarness/data/chats");
        fs::create_dir_all(&data)?;
        let chat = serde_json::json!({
            "version": 2,
            "id": "chat_abc123_1234abcd",
            "title": "Synthetic import",
            "createdAt": "2026-11-24T10:00:00.000Z",
            "updatedAt": "2026-11-24T10:00:00.000Z",
            "messages": [{
                "role": "user", "id": "msg_abc123_1234abcd",
                "content": "Synthetic only", "timestamp": 1795514400000i64
            }]
        });
        let original = serde_json::to_vec(&chat)?;
        fs::write(data.join("chat_abc123_1234abcd.json"), &original)?;
        let graph = source.join("config/LearnHarness/data/graph");
        fs::create_dir(&graph)?;
        fs::write(graph.join("format.json"), br#"{"version":1}"#)?;
        let node = serde_json::json!({
            "id":"n_import","name":"Synthetic node","statement":"A safe import keeps graph data.",
            "aliases":[],"createdAt":"2026-11-24T10:00:00.000Z",
            "provenance":[{"chatId":"chat_abc123_1234abcd","messageId":"msg_abc123_1234abcd"}]
        });
        fs::write(
            graph.join("nodes.jsonl"),
            [serde_json::to_vec(&node)?, b"\n".to_vec()].concat(),
        )?;
        let chain = serde_json::json!({
            "id":"arg_import","premises":["n_import"],"conclusion":"n_import",
            "createdAt":"2026-11-24T10:00:00.000Z",
            "provenance":[{"chatId":"chat_abc123_1234abcd","messageId":""}]
        });
        fs::write(
            graph.join("chains.jsonl"),
            [serde_json::to_vec(&chain)?, b"\n".to_vec()].concat(),
        )?;
        fs::write(
            graph.join("coverage.jsonl"),
            [
                serde_json::to_vec(&serde_json::json!({
                    "chatId":"chat_abc123_1234abcd",
                    "fp":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                    "tokens":1,"foldedAt":"2026-11-24T10:00:00.000Z"
                }))?,
                b"\n".to_vec(),
            ]
            .concat(),
        )?;
        fs::write(
            graph.join("positions.json"),
            br#"{"positions":{"n_import":{"x":1.0,"y":2.0}},"updatedAt":"2026-11-24T10:00:00.000Z"}"#,
        )?;
        fs::write(
            source.join("config/LearnHarness/data/settings.json"),
            b"{\"secret\":\"local\"}",
        )?;
        let snapshot = temporary.path().join("snapshot");
        let created = Command::new("btrfs")
            .args(["subvolume", "snapshot", "-r"])
            .arg(&source)
            .arg(&snapshot)
            .output()?;
        if !created.status.success() {
            eprintln!("Btrfs readonly snapshot unavailable; immutable import fixture skipped");
            return Ok(());
        }
        assert!(import_bundle(&source, learnharness_070::FORMAT).is_err());
        let (manifest, records) = import_bundle(&snapshot, learnharness_070::FORMAT)?;
        assert_eq!(manifest.format, learnharness_070::FORMAT);
        assert_eq!(records.len(), 6);
        assert_eq!(records["chats/chat_abc123_1234abcd.json"], original);
        assert!(!records.contains_key("settings.json"));
        assert_eq!(fs::read(data.join("chat_abc123_1234abcd.json"))?, original);
        let (migration, migrated) = import_bundle_from_format(
            &snapshot,
            learnharness_061::FORMAT,
            learnharness_070::FORMAT,
        )?;
        assert_eq!(migration.format, learnharness_070::FORMAT);
        assert_eq!(migrated, records);
        assert_eq!(migration.revision, manifest.revision);
        assert!(import_bundle_from_format(
            &snapshot,
            learnharness_070::FORMAT,
            learnharness_061::FORMAT,
        )
        .is_err());
        assert!(import_bundle_from_format(
            &source,
            learnharness_061::FORMAT,
            learnharness_070::FORMAT,
        )
        .is_err());
        let vault = temporary.path().join("vault");
        let generation = "session.12345678-1234-1234-1234-123456789abc";
        let destination = vault
            .join(generation)
            .join("config/LearnHarness/data/chats");
        fs::create_dir_all(&destination)?;
        fs::write(
            vault.join("profile-format"),
            format!("{}\n", learnharness_070::FORMAT),
        )?;
        fs::write(vault.join("current"), format!("{generation}\n"))?;
        fs::write(destination.join("chat_abc123_1234abcd.json"), &original)?;
        let refusal =
            crate::managed_profile::apply_initial_import(&vault, &manifest, &records).unwrap_err();
        assert!(refusal.to_string().contains("empty managed profile"));
        assert!(!vault.join("backups").exists());

        let empty_vault = temporary.path().join("empty-vault");
        fs::create_dir(&empty_vault)?;
        fs::write(
            empty_vault.join("profile-format"),
            format!("{}\n", learnharness_070::FORMAT),
        )?;
        fs::write(empty_vault.join("current"), format!("{generation}\n"))?;
        fs::write(empty_vault.join("active"), b"apply\n")?;
        let old = empty_vault.join(generation);
        assert!(Command::new("btrfs")
            .args(["subvolume", "create"])
            .arg(&old)
            .output()?
            .status
            .success());
        fs::create_dir_all(old.join("config/LearnHarness/data"))?;
        assert!(Command::new("btrfs")
            .args(["property", "set", "-ts"])
            .arg(&old)
            .args(["ro", "true"])
            .output()?
            .status
            .success());
        let receipt =
            crate::managed_profile::apply_initial_import(&empty_vault, &manifest, &records)?;
        assert_eq!(receipt["state"], "awaiting_readback");
        let current = fs::read_to_string(empty_vault.join("current"))?
            .trim()
            .to_owned();
        let applied = crate::managed_profile::Tree::records_for_format(
            &empty_vault.join(&current).join("config/LearnHarness/data"),
            learnharness_070::FORMAT,
        )?;
        assert_eq!(applied, records);
        assert!(empty_vault.join("apply.pending.json").exists());
        assert_eq!(fs::read(data.join("chat_abc123_1234abcd.json"))?, original);
        let backup = empty_vault
            .join("backups")
            .join(receipt["backup"].as_str().unwrap());
        assert!(crate::managed_profile::Tree::records_for_format(
            &backup.join("config/LearnHarness/data"),
            learnharness_070::FORMAT,
        )?
        .is_empty());
        for subvolume in [backup, empty_vault.join(current), old, snapshot, source] {
            assert!(Command::new("btrfs")
                .args(["property", "set", "-ts"])
                .arg(&subvolume)
                .args(["ro", "false"])
                .output()?
                .status
                .success());
            fs::remove_dir_all(subvolume)?;
        }
        Ok(())
    }
}
