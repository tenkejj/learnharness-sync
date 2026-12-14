//! Reviewed upstream build catalog, independent of the persisted-data parser.
//! An unknown AppImage is never selected merely because its version looks newer.
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use std::{
    cell::Cell,
    collections::BTreeSet,
    fs::{self, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::OnceLock,
    time::Duration,
};

thread_local! { static UPGRADING: Cell<bool> = const { Cell::new(false) }; }

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifiedBuild {
    pub version: String,
    pub filename: String,
    pub size: u64,
    pub sha256: String,
    pub wire_format: String,
    pub vault: String,
    pub release_key: String,
    pub source_tag: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupportMatrix {
    pub matrix_version: u32,
    pub schema_profile: String,
    pub schema_sources: std::collections::BTreeMap<String, String>,
    pub builds: Vec<VerifiedBuild>,
}

#[derive(Debug, Clone)]
pub struct SelectedBuild {
    pub build: VerifiedBuild,
    pub source: PathBuf,
    pub newer_unverified: Option<String>,
}

pub fn matrix() -> &'static SupportMatrix {
    static MATRIX: OnceLock<SupportMatrix> = OnceLock::new();
    MATRIX.get_or_init(|| {
        let value: SupportMatrix =
            serde_json::from_str(include_str!("../../../support/learnharness-builds.json"))
                .expect("Reviewed LearnHarness build catalog must parse");
        validate_matrix(&value).expect("Reviewed LearnHarness build catalog must be valid");
        value
    })
}

fn version_parts(version: &str) -> Option<(u32, u32, u32)> {
    let mut parts = version.split('.');
    let result = (
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    );
    parts.next().is_none().then_some(result)
}

fn valid_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn validate_matrix(value: &SupportMatrix) -> Result<()> {
    ensure!(value.matrix_version == 1, "Unknown support-matrix version");
    ensure!(
        value.schema_profile == "chat-v2-graph-v1-source-organization-v1-strict-text",
        "Unknown schema profile"
    );
    ensure!(
        value.schema_sources.len() == 4 && value.schema_sources.values().all(|v| valid_hash(v)),
        "Invalid upstream schema evidence"
    );
    ensure!(!value.builds.is_empty(), "Support matrix is empty");
    let mut versions = BTreeSet::new();
    let mut digests = BTreeSet::new();
    let mut previous_build = None;
    for build in &value.builds {
        ensure!(
            version_parts(&build.version).is_some(),
            "Invalid supported version"
        );
        ensure!(
            build.filename == format!("LearnHarness-{}-x86_64.AppImage", build.version),
            "Invalid supported asset name"
        );
        ensure!(
            build.source_tag == format!("v{}", build.version),
            "Invalid upstream tag"
        );
        ensure!(
            build.size > 100_000_000 && build.size < 500_000_000 && valid_hash(&build.sha256),
            "Invalid executable identity"
        );
        let version = version_parts(&build.version).unwrap();
        ensure!(
            previous_build.is_none_or(|previous| previous < version),
            "Supported versions must be ordered"
        );
        previous_build = Some(version);
        let generated_key = format!("v{}_{}_{}", version.0, version.1, version.2);
        ensure!(
            matches!(build.release_key.as_str(), "061" | "070" | "080")
                || build.release_key == generated_key,
            "Invalid managed release key"
        );
        ensure!(
            build.vault == "vault" || build.vault == format!("vault-{}", build.release_key),
            "Invalid managed vault"
        );
        ensure!(
            matches!(
                build.wire_format.as_str(),
                "learnharness-0.6.1-disposable-v1" | "learnharness-0.7.0-disposable-v1"
            ),
            "Unknown managed wire format"
        );
        ensure!(
            (build.release_key == "061"
                && build.vault == "vault"
                && build.wire_format == "learnharness-0.6.1-disposable-v1")
                || (build.release_key == "070"
                    && build.vault == "vault-070"
                    && build.wire_format == "learnharness-0.7.0-disposable-v1")
                || (version >= (0, 8, 0)
                    && build.release_key
                        == if version == (0, 8, 0) {
                            "080".to_owned()
                        } else {
                            generated_key
                        }
                    && build.vault == format!("vault-{}", build.release_key)
                    && build.wire_format == "learnharness-0.7.0-disposable-v1"),
            "Managed release identity mismatch"
        );
        ensure!(
            versions.insert(build.version.clone()) && digests.insert(build.sha256.clone()),
            "Duplicate verified build identity"
        );
    }
    Ok(())
}

fn cache_path(data: &Path, build: &VerifiedBuild) -> PathBuf {
    data.join("io.github.tenkejj.learnharness-sync/managed/pinned-images")
        .join(format!("{}.AppImage", build.sha256))
}

pub fn verify_image(path: &Path, build: &VerifiedBuild) -> Result<()> {
    crate::storage::safe_path(path)?;
    let mut source = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .with_context(|| format!("Cannot open pinned LearnHarness image: {}", path.display()))?;
    let metadata = source.metadata()?;
    ensure!(
        metadata.is_file()
            && metadata.len() == build.size
            && metadata.permissions().mode() & 0o111 != 0,
        "LearnHarness image size, type or permissions differ from the verified release"
    );
    let mut digest = ring::digest::Context::new(&ring::digest::SHA256);
    let mut buffer = [0u8; 64 * 1024];
    let mut count = 0u64;
    loop {
        let n = source.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        count = count.checked_add(n as u64).context("Image size overflow")?;
        ensure!(
            count <= build.size,
            "LearnHarness image grew while being checked"
        );
        digest.update(&buffer[..n]);
    }
    let actual: String = digest
        .finish()
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    ensure!(
        count == build.size && actual == build.sha256,
        "LearnHarness executable digest does not match the reviewed build"
    );
    Ok(())
}

fn managed_root(data: &Path) -> PathBuf {
    data.join("io.github.tenkejj.learnharness-sync/managed")
}

fn selected_marker(data: &Path) -> PathBuf {
    managed_root(data).join("selected-version")
}

fn pending_marker(data: &Path) -> PathBuf {
    managed_root(data).join("pending-upgrade")
}

fn previous_marker(data: &Path) -> PathBuf {
    managed_root(data).join("previous-version")
}

pub fn previous_version(data: &Path) -> Result<Option<String>> {
    let path = previous_marker(data);
    crate::storage::safe_path(&path)?;
    if !path.try_exists()? && !path.is_symlink() {
        return Ok(None);
    }
    let bytes = crate::storage::read(&path, 32)?;
    let value = std::str::from_utf8(&bytes)?;
    let version = value.trim_end_matches('\n');
    ensure!(
        value == format!("{version}\n")
            && matrix().builds.iter().any(|build| build.version == version),
        "Invalid previous upstream version marker"
    );
    Ok(Some(version.to_owned()))
}

fn upgrade_lock(data: &Path) -> Result<std::fs::File> {
    crate::storage::private_dir(&managed_root(data))?;
    let path = managed_root(data).join("upgrade.lock");
    crate::storage::safe_path(&path)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)?;
    fs2::FileExt::try_lock_exclusive(&file).context("A LearnHarness upgrade is in progress")?;
    Ok(file)
}

fn recover_interrupted_upgrade(data: &Path) -> Result<()> {
    let path = pending_marker(data);
    crate::storage::safe_path(&path)?;
    if !path.try_exists()? && !path.is_symlink() {
        return Ok(());
    }
    if UPGRADING.with(Cell::get) {
        return Ok(());
    }
    let _lock = upgrade_lock(data)?;
    if !path.try_exists()? && !path.is_symlink() {
        return Ok(());
    }
    let value = crate::storage::read(&path, 64)?;
    let value = std::str::from_utf8(&value)?;
    let (old, new) = value
        .trim_end_matches('\n')
        .split_once(' ')
        .context("Invalid upgrade recovery marker")?;
    ensure!(
        value == format!("{old} {new}\n")
            && matrix().builds.iter().any(|build| build.version == old)
            && matrix().builds.iter().any(|build| build.version == new),
        "Invalid upgrade recovery marker"
    );
    select_cached(data, old)?;
    fs::remove_file(path)?;
    crate::storage::sync_dir(&managed_root(data))?;
    Ok(())
}

pub struct UpgradeGuard {
    data: PathBuf,
    old: String,
    _lock: std::fs::File,
}

impl UpgradeGuard {
    pub fn finish(self) -> Result<()> {
        crate::storage::atomic(
            &previous_marker(&self.data),
            format!("{}\n", self.old).as_bytes(),
        )?;
        self.clear()
    }

    pub fn rollback(self) -> Result<()> {
        select_cached(&self.data, &self.old)?;
        self.clear()
    }

    fn clear(&self) -> Result<()> {
        fs::remove_file(pending_marker(&self.data))?;
        crate::storage::sync_dir(&managed_root(&self.data))
    }
}

impl Drop for UpgradeGuard {
    fn drop(&mut self) {
        UPGRADING.with(|flag| flag.set(false));
    }
}

pub fn begin_upgrade(data: &Path, old: &str, new: &str) -> Result<UpgradeGuard> {
    ensure!(
        !UPGRADING.with(Cell::get),
        "Nested upstream upgrade refused"
    );
    let lock = upgrade_lock(data)?;
    ensure!(
        !pending_marker(data).try_exists()?,
        "Recover the interrupted upstream upgrade first"
    );
    let selected = selected_version(data)?.context("No active upstream version")?;
    let source = matrix()
        .builds
        .iter()
        .find(|build| build.version == old)
        .context("Unknown source upstream build")?;
    let target = matrix()
        .builds
        .iter()
        .find(|build| build.version == new)
        .context("Unknown target upstream build")?;
    ensure!(
        selected == old
            && version_parts(old).unwrap() >= (0, 7, 0)
            && version_parts(new).unwrap() > version_parts(old).unwrap()
            && source.wire_format == target.wire_format,
        "This upstream migration is not qualified"
    );
    verify_image(&cache_path(data, target), target)?;
    crate::storage::atomic(&pending_marker(data), format!("{old} {new}\n").as_bytes())?;
    UPGRADING.with(|flag| flag.set(true));
    Ok(UpgradeGuard {
        data: data.to_owned(),
        old: old.to_owned(),
        _lock: lock,
    })
}

fn selected_version(data: &Path) -> Result<Option<String>> {
    recover_interrupted_upgrade(data)?;
    let path = selected_marker(data);
    crate::storage::safe_path(&path)?;
    if !path.try_exists()? && !path.is_symlink() {
        return Ok(None);
    }
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    ensure!(file.metadata()?.is_file(), "Invalid managed version marker");
    let mut value = String::new();
    file.take(32).read_to_string(&mut value)?;
    let version = value.trim_end_matches('\n');
    ensure!(
        value == format!("{version}\n")
            && matrix().builds.iter().any(|build| build.version == version),
        "Unknown managed LearnHarness version marker"
    );
    Ok(Some(version.to_owned()))
}

fn chosen_build(data: &Path) -> Result<VerifiedBuild> {
    ensure!(data.is_absolute(), "Absolute Sync data directory required");
    if let Some(version) = selected_version(data)? {
        return Ok(matrix()
            .builds
            .iter()
            .find(|build| build.version == version)
            .unwrap()
            .clone());
    }
    // Existing users keep the newest already pinned build. A newly qualified
    // release is downloaded separately and never silently switches their vault.
    let mut cached = Vec::new();
    for build in &matrix().builds {
        let path = cache_path(data, build);
        crate::storage::safe_path(&path)?;
        if path.try_exists()? || path.is_symlink() {
            verify_image(&path, build)?;
            cached.push(build.clone());
        }
    }
    Ok(cached
        .into_iter()
        .last()
        .unwrap_or_else(|| matrix().builds.last().unwrap().clone()))
}

pub fn detect(_home: &Path, data: &Path) -> Result<SelectedBuild> {
    let build = chosen_build(data)?;
    let source = cache_path(data, &build);
    verify_image(&source, &build)
        .context("Verified upstream image is not cached; Sync can download it")?;
    Ok(SelectedBuild {
        build,
        source,
        newer_unverified: None,
    })
}

pub fn download_verified(build: &VerifiedBuild, data: &Path) -> Result<PathBuf> {
    ensure!(data.is_absolute(), "Absolute Sync data directory required");
    let target = cache_path(data, build);
    let directory = target.parent().context("Pinned image directory missing")?;
    crate::storage::private_dir(directory)?;
    let lock_path = managed_root(data).join("download.lock");
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(lock_path)?;
    fs2::FileExt::lock_exclusive(&lock)?;
    if target.try_exists()? || target.is_symlink() {
        verify_image(&target, build)?;
        return Ok(target);
    }
    let temporary = directory.join(format!(".download-{}", crate::storage::nonce()?));
    let result = (|| {
        let url = format!(
            "https://github.com/amosblomqvist/learnharness/releases/download/{}/{}",
            build.source_tag, build.filename
        );
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::blocking::Client::builder()
            .https_only(true)
            .timeout(Duration::from_secs(300))
            .build()?;
        let response = client.get(url).send()?.error_for_status()?;
        if let Some(length) = response.content_length() {
            ensure!(
                length == build.size,
                "Upstream image length differs from reviewed build"
            );
        }
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o700)
            .custom_flags(libc::O_NOFOLLOW)
            .open(&temporary)?;
        let bytes = std::io::copy(&mut response.take(build.size + 1), &mut output)?;
        ensure!(
            bytes == build.size,
            "Upstream image size differs from reviewed build"
        );
        output.flush()?;
        output.sync_all()?;
        verify_image(&temporary, build)?;
        fs::rename(&temporary, &target)?;
        crate::storage::sync_dir(directory)?;
        verify_image(&target, build)?;
        Ok::<(), anyhow::Error>(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result?;
    Ok(target)
}

pub fn ensure_selected(data: &Path) -> Result<SelectedBuild> {
    let build = chosen_build(data)?;
    let source = download_verified(&build, data)?;
    if selected_version(data)?.is_none() {
        crate::storage::private_dir(&managed_root(data))?;
        crate::storage::atomic(
            &selected_marker(data),
            format!("{}\n", build.version).as_bytes(),
        )?;
    }
    Ok(SelectedBuild {
        build,
        source,
        newer_unverified: None,
    })
}

pub fn ensure_selected_from_env() -> Result<SelectedBuild> {
    ensure_selected(&data_from_env()?)
}

pub fn data_from_env() -> Result<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME").context("HOME is unavailable")?);
    ensure!(home.is_absolute(), "Absolute HOME required");
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share"));
    ensure!(data.is_absolute(), "Absolute Sync data directory required");
    Ok(data)
}

pub fn prepare_latest(data: &Path) -> Result<SelectedBuild> {
    let build = matrix()
        .builds
        .last()
        .context("No qualified upstream builds")?
        .clone();
    let source = download_verified(&build, data)?;
    Ok(SelectedBuild {
        build,
        source,
        newer_unverified: None,
    })
}

pub fn select_cached(data: &Path, version: &str) -> Result<()> {
    let build = matrix()
        .builds
        .iter()
        .find(|build| build.version == version)
        .context("Unknown or unqualified upstream version")?;
    verify_image(&cache_path(data, build), build)?;
    crate::storage::private_dir(&managed_root(data))?;
    crate::storage::atomic(&selected_marker(data), format!("{version}\n").as_bytes())
}

pub fn status(data: &Path) -> Result<serde_json::Value> {
    let active = chosen_build(data)?;
    let mut builds = Vec::new();
    let mut selected_cached = false;
    for build in &matrix().builds {
        let cached = cache_path(data, build);
        crate::storage::safe_path(&cached)?;
        let ready = if cached.try_exists()? || cached.is_symlink() {
            verify_image(&cached, build)?;
            true
        } else {
            false
        };
        if active.version == build.version {
            selected_cached = ready;
        }
        builds.push(serde_json::json!({
            "version":build.version,
            "schema":build.wire_format,
            "cached":ready,
            "selected":active.version == build.version,
        }));
    }
    Ok(serde_json::json!({
        "selected":active.version,
        "selected_cached":selected_cached,
        "latest_qualified":matrix().builds.last().unwrap().version,
        "previous":previous_version(data)?,
        "builds":builds,
        "source":"sync-managed-exact-binary-cache",
    }))
}

pub fn detect_from_env() -> Result<SelectedBuild> {
    let home = PathBuf::from(std::env::var_os("HOME").context("HOME is unavailable")?);
    let data = data_from_env()?;
    detect(&home, &data)
}

/// Keep the already verified AppImage in this user's private application data.
/// It is checked again on every later use and never copied into the UID vault.
pub fn retain_verified_image(selected: &SelectedBuild, data: &Path) -> Result<PathBuf> {
    let target = cache_path(data, &selected.build);
    let directory = target.parent().context("Pinned image directory missing")?;
    crate::storage::private_dir(directory)?;
    if target.try_exists()? || target.is_symlink() {
        verify_image(&target, &selected.build)?;
        return Ok(target);
    }
    let temporary = directory.join(format!(".image-{}", crate::storage::nonce()?));
    let result = (|| {
        let mut input = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW)
            .open(&selected.source)?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o700)
            .open(&temporary)?;
        std::io::copy(&mut input, &mut output)?;
        output.flush()?;
        output.sync_all()?;
        verify_image(&temporary, &selected.build)?;
        fs::rename(&temporary, &target)?;
        crate::storage::sync_dir(directory)?;
        verify_image(&target, &selected.build)?;
        Ok::<_, anyhow::Error>(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::TempDir;

    #[test]
    fn catalog_is_reviewed_and_versions_are_distinct_from_schema() {
        let builds = &matrix().builds;
        assert!(builds.len() >= 3);
        assert_eq!(builds[0].version, "0.6.1");
        assert_eq!(builds[1].version, "0.7.0");
        assert_eq!(builds[2].version, "0.8.0");
        assert_ne!(builds[0].sha256, builds[1].sha256);
        assert_ne!(builds[0].wire_format, builds[1].wire_format);
        assert_eq!(builds[1].wire_format, builds[2].wire_format);
        assert_eq!(
            matrix().schema_profile,
            "chat-v2-graph-v1-source-organization-v1-strict-text"
        );
    }

    #[test]
    fn ordinary_installation_is_never_used_as_a_managed_executable() {
        let temp = TempDir::new().unwrap();
        let apps = temp.path().join("home/Applications");
        fs::create_dir_all(&apps).unwrap();
        File::create(apps.join("LearnHarness-0.9.0-x86_64.AppImage")).unwrap();
        let error = detect(&temp.path().join("home"), &temp.path().join("data")).unwrap_err();
        assert!(error.to_string().contains("not cached"));
        File::create(apps.join("LearnHarness-0.7.0-x86_64.AppImage")).unwrap();
        let error = detect(&temp.path().join("home"), &temp.path().join("data")).unwrap_err();
        assert!(error.to_string().contains("not cached"));
    }
}
