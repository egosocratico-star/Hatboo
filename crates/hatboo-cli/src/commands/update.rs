use anyhow::{bail, Context, Result};
use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use sigstore_verify::{
    trust_root::{TrustedRoot, SIGSTORE_PRODUCTION_TRUSTED_ROOT},
    types::Bundle,
    verify, VerificationPolicy,
};
use std::cmp::Ordering;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Owner/name of the repository that publishes Hatboo releases.
const RELEASE_REPO: &str = "egosocratico-star/Hatboo";
/// Workflow file that signs release assets.
const RELEASE_WORKFLOW: &str = "release.yml";
/// OIDC issuer of GitHub Actions, asserted by Sigstore certificates.
const GITHUB_ACTIONS_ISSUER: &str = "https://token.actions.githubusercontent.com";

/// GitHub Releases API endpoint for Hatboo updates.
pub const UPDATE_ENDPOINT: Option<&str> =
    Some("https://api.github.com/repos/egosocratico-star/Hatboo/releases/latest");

/// Smallest plausible Hatboo binary, in bytes.
///
/// A truncated download would otherwise be installed as a binary that cannot
/// start, and the failure would only surface on the next launch.
const MIN_BINARY_BYTES: usize = 1_000_000;

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    /// API URL used to download the asset. Works without credentials for
    /// public releases; a token raises the GitHub API rate limit.
    url: String,
}

fn expected_asset_name() -> &'static str {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        "hatboo-x86_64-pc-windows-msvc.zip"
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        "hatboo-aarch64-apple-darwin.zip"
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        "hatboo-x86_64-apple-darwin.zip"
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        "hatboo-x86_64-unknown-linux-gnu.zip"
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        "hatboo-aarch64-unknown-linux-gnu.zip"
    }
    #[cfg(not(any(
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
    )))]
    {
        "hatboo"
    }
}

fn auth_token() -> Option<String> {
    std::env::var("GITHUB_TOKEN")
        .or_else(|_| std::env::var("GH_TOKEN"))
        .ok()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
}

/// A parsed semantic version: numeric core plus optional prerelease identifiers.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Version {
    /// Numeric core, e.g. `[0, 1, 1]`.
    core: Vec<u64>,
    /// Dot-separated prerelease identifiers, e.g. `["rc", "1"]`.
    ///
    /// Empty means a stable release, which outranks any prerelease sharing the
    /// same core.
    prerelease: Vec<String>,
}

/// Parses `1.2.3`, `v1.2.3`, `1.2.3-rc.1` or `1.2.3+build` into a [`Version`].
///
/// Build metadata after `+` is ignored for precedence, as semver requires.
fn parse_version(input: &str) -> Option<Version> {
    let cleaned = input.trim().trim_start_matches('v');
    let without_build = cleaned.split('+').next().unwrap_or(cleaned);

    let (core_part, prerelease_part) = match without_build.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (without_build, None),
    };

    if core_part.is_empty() {
        return None;
    }
    let core: Vec<u64> = core_part
        .split('.')
        .map(|part| part.parse::<u64>().ok())
        .collect::<Option<Vec<u64>>>()?;
    if core.is_empty() {
        return None;
    }

    let prerelease = prerelease_part
        .map(|pre| pre.split('.').map(|id| id.to_string()).collect())
        .unwrap_or_default();

    Some(Version { core, prerelease })
}

/// Compares prerelease identifier lists per semver.
///
/// Numeric identifiers compare numerically and rank below alphanumeric ones.
/// When every compared identifier is equal, the longer list has higher
/// precedence.
fn compare_prerelease(a: &[String], b: &[String]) -> Ordering {
    for i in 0..a.len().max(b.len()) {
        let (Some(x), Some(y)) = (a.get(i), b.get(i)) else {
            return a.len().cmp(&b.len());
        };
        let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(nx), Ok(ny)) => nx.cmp(&ny),
            (Ok(_), Err(_)) => Ordering::Less,
            (Err(_), Ok(_)) => Ordering::Greater,
            (Err(_), Err(_)) => x.as_str().cmp(y.as_str()),
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    Ordering::Equal
}

/// Whether `candidate` is a strictly newer release than `current`.
///
/// Prereleases are handled per semver: `0.2.0-rc.1` is **older** than `0.2.0`,
/// so a user on a stable build is never pushed a beta of the same version.
fn is_newer(candidate: &str, current: &str) -> bool {
    let (Some(candidate), Some(current)) = (parse_version(candidate), parse_version(current))
    else {
        // Unparseable tags fall back to plain inequality so the user can still act.
        return candidate.trim() != current.trim();
    };

    // Numeric core, zero-padded so `0.2` and `0.2.0` compare equal.
    let len = candidate.core.len().max(current.core.len());
    for i in 0..len {
        let a = candidate.core.get(i).copied().unwrap_or(0);
        let b = current.core.get(i).copied().unwrap_or(0);
        if a != b {
            return a > b;
        }
    }

    // Same core: a stable release outranks any prerelease.
    if candidate.prerelease.is_empty() && !current.prerelease.is_empty() {
        return true;
    }
    if !candidate.prerelease.is_empty() && current.prerelease.is_empty() {
        return false;
    }

    compare_prerelease(&candidate.prerelease, &current.prerelease) == Ordering::Greater
}

/// Best-effort removal of the previous binary left behind by an in-place update.
///
/// On Windows the running executable cannot be overwritten, so it is renamed to
/// `*.old` and replaced; the leftover is deleted on the next launch.
pub fn cleanup_stale_backup() {
    let Ok(current) = std::env::current_exe() else {
        return;
    };
    let backup = backup_path(&current);
    if backup.exists() {
        // Still locked if the old process is somehow alive; ignore and retry later.
        let _ = std::fs::remove_file(&backup);
    }
}

fn backup_path(current: &Path) -> PathBuf {
    let mut name = current.file_name().unwrap_or_default().to_os_string();
    name.push(".old");
    current.with_file_name(name)
}

/// Name of the binary inside a release archive, for this platform.
fn expected_binary_name() -> &'static str {
    if cfg!(windows) {
        "hatboo.exe"
    } else {
        "hatboo"
    }
}

fn extract_binary_from_zip(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).context("release asset is not a zip")?;
    let wanted = expected_binary_name();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).context("failed to read zip entry")?;
        if !entry.is_file() {
            continue;
        }
        let name = match entry.name() {
            Ok(name) => name.to_string(),
            Err(_) => continue,
        };
        let file_name = name.rsplit(['/', '\\']).next().unwrap_or(&name);
        // Match only this platform's binary name. Accepting `hatboo.exe` on
        // Linux or macOS would extract a Windows executable that cannot run.
        if file_name == wanted {
            let mut buf = Vec::with_capacity(entry.size() as usize);
            entry
                .read_to_end(&mut buf)
                .context("failed to extract the hatboo binary from the zip")?;
            if buf.is_empty() {
                bail!("extracted binary is empty");
            }
            return Ok(buf);
        }
    }
    bail!("no '{wanted}' binary found inside the release asset")
}

/// Parses the digest out of a `.sha256` sidecar (`<hex>` or `<hex>  <file>`).
fn parse_sha256_sidecar(text: &str) -> Option<String> {
    let first = text.split_whitespace().next()?;
    let hex = first.trim_start_matches("sha256:");
    (hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| hex.to_ascii_lowercase())
}

/// Checks `bytes` against an expected SHA-256 digest.
fn verify_sha256(bytes: &[u8], expected: &str) -> Result<()> {
    let actual = hatboo::utils::bytes_to_hex(Sha256::digest(bytes));
    if actual != expected.to_ascii_lowercase() {
        bail!(
            "downloaded asset failed its SHA-256 check (expected {expected}, got {actual}); \
             refusing to install it"
        );
    }
    Ok(())
}

/// Replaces the running executable with `bytes`.
///
/// Writes a sibling temp file first so a failure never leaves a truncated
/// binary behind, and rolls back if the swap fails.
fn install_binary(bytes: &[u8]) -> Result<PathBuf> {
    let current = std::env::current_exe().context("cannot locate the current executable")?;
    let dir = current
        .parent()
        .context("current executable has no parent directory")?;

    let tmp_path = dir.join(format!(".hatboo-update-{}.tmp", std::process::id()));
    let _ = std::fs::remove_file(&tmp_path);
    std::fs::write(&tmp_path, bytes).context("failed to write the new binary")?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(0o755))
            .context("failed to mark the new binary as executable")?;
        std::fs::rename(&tmp_path, &current).context("failed to replace the running binary")?;
    }

    #[cfg(windows)]
    {
        let backup = backup_path(&current);
        let _ = std::fs::remove_file(&backup);
        std::fs::rename(&current, &backup).context("failed to move the running binary aside")?;
        if let Err(e) = std::fs::copy(&tmp_path, &current) {
            // Roll back so the user is not left without a working binary.
            let _ = std::fs::rename(&backup, &current);
            let _ = std::fs::remove_file(&tmp_path);
            return Err(e).context("failed to install the new binary");
        }
        let _ = std::fs::remove_file(&tmp_path);
    }

    Ok(current)
}

/// Certificate identity expected from a release signed by this repository's
/// release workflow at `tag` (GitHub Actions keyless OIDC).
fn release_signer_identity(tag: &str) -> String {
    format!(
        "https://github.com/{RELEASE_REPO}/.github/workflows/{RELEASE_WORKFLOW}@refs/tags/{tag}"
    )
}

/// Verifies a Sigstore bundle (produced by `cosign sign-blob`) over the
/// downloaded asset, requiring the signature to come from the release workflow.
fn verify_sigstore_bundle(artifact: &[u8], bundle_json: &str, tag: &str) -> Result<()> {
    let bundle = Bundle::from_json(bundle_json)
        .map_err(|e| anyhow::anyhow!("release signature is not a valid Sigstore bundle: {e}"))?;
    let trusted_root = TrustedRoot::from_json(SIGSTORE_PRODUCTION_TRUSTED_ROOT)
        .map_err(|e| anyhow::anyhow!("failed to load the Sigstore trust root: {e}"))?;
    let policy = VerificationPolicy::new(release_signer_identity(tag), GITHUB_ACTIONS_ISSUER);
    verify(artifact, &bundle, &policy, &trusted_root)
        .map_err(|e| anyhow::anyhow!("release signature verification failed: {e}"))?;
    Ok(())
}

/// Downloads a small text asset (the checksum sidecar) from a release.
async fn download_text_asset(
    client: &reqwest::Client,
    asset: &GithubAsset,
    token: Option<&str>,
) -> Result<String> {
    let mut request = client
        .get(&asset.url)
        .header(ACCEPT, "application/octet-stream")
        .header(USER_AGENT, "hatboo-updater");
    if let Some(token) = token {
        request = request.header(AUTHORIZATION, format!("Bearer {token}"));
    }
    let response = request
        .send()
        .await
        .context("Failed to download the release checksum")?;
    if !response.status().is_success() {
        bail!("Checksum download failed with HTTP {}", response.status());
    }
    response
        .text()
        .await
        .context("Failed to read the release checksum")
}

pub async fn update(check_only: bool) -> Result<()> {
    let Some(endpoint) = UPDATE_ENDPOINT else {
        println!("Hatboo self-update is disabled.");
        return Ok(());
    };

    let current_version = env!("CARGO_PKG_VERSION");
    println!("Checking for Hatboo updates (current: v{current_version})...");

    let token = auth_token();
    let client = reqwest::Client::new();
    let mut req = client
        .get(endpoint)
        .header(USER_AGENT, format!("hatboo/{current_version}"))
        .header(ACCEPT, "application/vnd.github+json");

    if let Some(token) = token.as_deref() {
        req = req.header(AUTHORIZATION, format!("Bearer {token}"));
    }

    let resp = req
        .send()
        .await
        .context("Failed to reach the Hatboo release endpoint")?;

    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        println!("No published releases found yet at {endpoint}.");
        println!("Check the release page or your network connection and try again.");
        return Ok(());
    }

    if !resp.status().is_success() {
        bail!("Update check failed with HTTP {}", resp.status());
    }

    let release: GithubRelease = resp
        .json()
        .await
        .context("Failed to parse GitHub release metadata")?;

    if !is_newer(&release.tag_name, current_version) {
        println!("Hatboo v{current_version} is already up to date.");
        return Ok(());
    }

    println!(
        "New version available: {} (current: v{current_version})",
        release.tag_name
    );
    println!("Release page: {}", release.html_url);

    let asset_name = expected_asset_name();
    // Match the exact asset for this platform and architecture. Accepting any
    // `.exe` here would let a Windows binary be installed on Linux or macOS.
    let Some(asset) = release.assets.iter().find(|a| a.name == asset_name) else {
        println!("No prebuilt asset named '{asset_name}' was attached to this release.");
        if !release.assets.is_empty() {
            println!("Assets available in this release:");
            for available in &release.assets {
                println!("  - {}", available.name);
            }
        }
        return Ok(());
    };

    if check_only {
        println!("Download asset: {}", asset.browser_download_url);
        println!("Run `hatboo update` without --check to install it.");
        return Ok(());
    }

    println!("Downloading {}...", asset.name);
    let mut download = client
        .get(&asset.url)
        .header(ACCEPT, "application/octet-stream")
        .header(USER_AGENT, format!("hatboo/{current_version}"));
    if let Some(token) = token.as_deref() {
        download = download.header(AUTHORIZATION, format!("Bearer {token}"));
    }
    let download = download
        .send()
        .await
        .context("Failed to download the release asset")?;
    if !download.status().is_success() {
        bail!("Asset download failed with HTTP {}", download.status());
    }
    let bytes = download
        .bytes()
        .await
        .context("Failed to read the release asset")?;

    // Verify the published checksum before touching the installed binary.
    // Releases without a sidecar (older tags) still install, with a warning.
    let checksum_name = format!("{}.sha256", asset.name);
    match release.assets.iter().find(|a| a.name == checksum_name) {
        Some(checksum_asset) => {
            let expected = download_text_asset(&client, checksum_asset, token.as_deref()).await?;
            let expected = parse_sha256_sidecar(&expected).with_context(|| {
                format!("'{checksum_name}' does not contain a valid SHA-256 digest")
            })?;
            verify_sha256(&bytes, &expected)?;
            println!("Checksum verified ({checksum_name}).");
        }
        None => println!("Warning: '{checksum_name}' was not published; skipping checksum check."),
    }

    // Verify the Sigstore signature when the release publishes one. Older
    // releases have none, so they still install after the checksum check.
    let bundle_name = format!("{}.sigstore.json", asset.name);
    match release.assets.iter().find(|a| a.name == bundle_name) {
        Some(bundle_asset) => {
            let bundle_json = download_text_asset(&client, bundle_asset, token.as_deref()).await?;
            verify_sigstore_bundle(&bytes, &bundle_json, &release.tag_name)?;
            println!("Signature verified ({bundle_name}).");
        }
        None => println!("Warning: '{bundle_name}' was not published; skipping signature check."),
    }

    let binary = if asset.name.ends_with(".zip") {
        extract_binary_from_zip(&bytes)?
    } else {
        // A raw binary asset. Refuse anything that still looks like an archive:
        // installing a tarball as if it were an executable produces a binary
        // that cannot start, and the failure only surfaces on the next launch.
        if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"\x1f\x8b") {
            bail!(
                "asset '{}' is an archive, not a binary. This build can only extract .zip assets; \
                 publish a .zip asset for this platform.",
                asset.name
            );
        }
        bytes.to_vec()
    };

    // A truncated download would install a binary that cannot start.
    if binary.len() < MIN_BINARY_BYTES {
        bail!(
            "downloaded binary is only {} bytes, too small to be a valid Hatboo build",
            binary.len()
        );
    }

    let installed = install_binary(&binary)?;
    println!(
        "Updated Hatboo to {} at {}",
        release.tag_name,
        installed.display()
    );
    println!("Restart the CLI to use the new version.");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_signer_identity_names_the_workflow_and_tag() {
        assert_eq!(
            release_signer_identity("v0.2.2"),
            "https://github.com/egosocratico-star/Hatboo/.github/workflows/release.yml@refs/tags/v0.2.2"
        );
    }

    #[test]
    fn rejects_a_malformed_sigstore_bundle() {
        let error = verify_sigstore_bundle(b"artifact", "not a bundle", "v0.2.2").unwrap_err();
        assert!(
            format!("{error:#}").contains("Sigstore bundle"),
            "unexpected error: {error:#}"
        );
    }

    #[test]
    fn parses_sha256_sidecar_formats() {
        let hash = "a".repeat(64);
        assert_eq!(parse_sha256_sidecar(&hash), Some(hash.clone()));
        assert_eq!(
            parse_sha256_sidecar(&format!("{hash}  hatboo-x86_64-pc-windows-msvc.zip")),
            Some(hash.clone())
        );
        assert_eq!(
            parse_sha256_sidecar(&format!("{} *hatboo\n", hash.to_uppercase())),
            Some(hash)
        );
        assert_eq!(parse_sha256_sidecar("not a digest"), None);
        assert_eq!(parse_sha256_sidecar(""), None);
    }

    #[test]
    fn verifies_matching_and_rejects_mismatched_checksums() {
        let bytes = b"hatboo binary";
        let digest = hatboo::utils::bytes_to_hex(Sha256::digest(bytes));
        assert!(verify_sha256(bytes, &digest).is_ok());
        assert!(verify_sha256(bytes, &digest.to_uppercase()).is_ok());
        let wrong = "0".repeat(64);
        assert!(verify_sha256(bytes, &wrong).is_err());
    }

    #[test]
    fn parses_plain_and_prefixed_versions() {
        assert_eq!(
            parse_version("1.2.3"),
            Some(Version {
                core: vec![1, 2, 3],
                prerelease: vec![]
            })
        );
        assert_eq!(
            parse_version("v1.2.3"),
            Some(Version {
                core: vec![1, 2, 3],
                prerelease: vec![]
            })
        );
        assert_eq!(parse_version("nope"), None);
    }

    #[test]
    fn parses_prerelease_and_build_metadata() {
        assert_eq!(
            parse_version("v0.1.0-rc.1"),
            Some(Version {
                core: vec![0, 1, 0],
                prerelease: vec!["rc".to_string(), "1".to_string()]
            })
        );
        // Build metadata does not affect precedence.
        assert_eq!(
            parse_version("1.2.3+build.5"),
            Some(Version {
                core: vec![1, 2, 3],
                prerelease: vec![]
            })
        );
    }

    #[test]
    fn compares_versions_numerically_not_lexically() {
        // Lexical comparison would consider "0.1.9" > "0.1.10".
        assert!(is_newer("v0.1.10", "0.1.9"));
        assert!(!is_newer("v0.1.9", "0.1.10"));
        assert!(is_newer("v1.0.0", "0.99.99"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("v0.0.9", "0.1.0"));
    }

    #[test]
    fn treats_shorter_versions_as_zero_padded() {
        assert!(is_newer("v0.2", "0.1.9"));
        assert!(!is_newer("v0.1", "0.1.0"));
    }

    #[test]
    fn stable_release_outranks_prerelease_of_same_core() {
        // A user on a stable build must never be pushed a beta of the same
        // version. Ignoring prereleases made "0.2.0-beta.1" look newer.
        assert!(is_newer("0.2.0", "0.2.0-rc.1"));
        assert!(!is_newer("0.2.0-rc.1", "0.2.0"));
    }

    #[test]
    fn prerelease_never_wins_on_a_higher_core_against_stable() {
        // A newer core still wins even when the candidate is a prerelease.
        assert!(is_newer("0.3.0-beta.1", "0.2.0"));
        assert!(!is_newer("0.2.0", "0.3.0-beta.1"));
    }

    #[test]
    fn compares_prerelease_identifiers_per_semver() {
        // Numeric identifiers compare numerically, not lexically.
        assert!(is_newer("1.0.0-rc.10", "1.0.0-rc.9"));
        assert!(!is_newer("1.0.0-rc.9", "1.0.0-rc.10"));

        // A longer identifier list wins when all preceding ones are equal.
        assert!(is_newer("1.0.0-rc.1.1", "1.0.0-rc.1"));

        // Alphanumeric ranks above numeric.
        assert!(is_newer("1.0.0-alpha", "1.0.0-1"));

        // Equal prereleases are not newer.
        assert!(!is_newer("1.0.0-rc.1", "1.0.0-rc.1"));
    }

    #[test]
    fn falls_back_to_inequality_for_unparseable_tags() {
        assert!(is_newer("nightly", "0.1.1"));
        assert!(!is_newer("0.1.1", "0.1.1"));
    }

    #[test]
    fn expected_binary_name_matches_platform() {
        let expected = if cfg!(windows) {
            "hatboo.exe"
        } else {
            "hatboo"
        };
        assert_eq!(expected_binary_name(), expected);
    }

    #[test]
    fn extracts_binary_from_nested_zip_entry() {
        use std::io::Write;
        let mut buf = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
            let options: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default();
            writer
                .start_file(format!("nested/{}", expected_binary_name()), options)
                .unwrap();
            writer.write_all(b"binary-bytes").unwrap();
            writer.finish().unwrap();
        }
        let extracted = extract_binary_from_zip(&buf).expect("should extract");
        assert_eq!(extracted, b"binary-bytes");
    }

    #[test]
    fn rejects_zip_without_binary() {
        use std::io::Write;
        let mut buf = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
            let options: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default();
            writer.start_file("README.md", options).unwrap();
            writer.write_all(b"nope").unwrap();
            writer.finish().unwrap();
        }
        assert!(extract_binary_from_zip(&buf).is_err());
    }

    #[test]
    fn rejects_wrong_platform_binary_inside_zip() {
        use std::io::Write;
        // The other platform's executable must never be extracted. Before this
        // fix both names were accepted, so a Windows binary could be installed
        // on Linux or macOS.
        let wrong = if cfg!(windows) {
            "hatboo"
        } else {
            "hatboo.exe"
        };
        let mut buf = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
            let options: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default();
            writer.start_file(wrong, options).unwrap();
            writer.write_all(b"wrong-platform").unwrap();
            writer.finish().unwrap();
        }
        assert!(extract_binary_from_zip(&buf).is_err());
    }

    #[test]
    fn expected_asset_name_is_an_exact_platform_match() {
        // The fallback that accepted any `.exe` is gone; the name must be one
        // of the documented per-platform assets, never a bare executable.
        let name = expected_asset_name();
        assert!(name.starts_with("hatboo-"), "unexpected asset name: {name}");
    }

    #[test]
    fn backup_path_appends_old_suffix() {
        let path = backup_path(Path::new("C:/tools/hatboo.exe"));
        assert!(path.to_string_lossy().ends_with("hatboo.exe.old"));
    }
}
