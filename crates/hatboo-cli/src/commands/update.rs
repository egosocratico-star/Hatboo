use anyhow::{bail, Context, Result};
use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use serde::Deserialize;
use std::io::Read;
use std::path::{Path, PathBuf};

/// GitHub Releases API endpoint for Hatboo updates.
pub const UPDATE_ENDPOINT: Option<&str> =
    Some("https://api.github.com/repos/egosocratico-star/Hatboo/releases/latest");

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
    /// API URL. Required to download assets from a private repository.
    url: String,
}

fn expected_asset_name() -> &'static str {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        "hatboo-x86_64-pc-windows-msvc.zip"
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        "hatboo-aarch64-apple-darwin.tar.gz"
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        "hatboo-x86_64-apple-darwin.tar.gz"
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        "hatboo-x86_64-unknown-linux-gnu.tar.gz"
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        "hatboo-aarch64-unknown-linux-gnu.tar.gz"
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

/// Parses `1.2.3`, `v1.2.3` or `1.2.3-rc.1` into a comparable numeric vector.
fn parse_version(input: &str) -> Option<Vec<u64>> {
    let cleaned = input.trim().trim_start_matches('v');
    let core = cleaned
        .split(['-', '+'])
        .next()
        .unwrap_or(cleaned)
        .to_string();
    if core.is_empty() {
        return None;
    }
    core.split('.')
        .map(|part| part.parse::<u64>().ok())
        .collect::<Option<Vec<u64>>>()
}

fn is_newer(candidate: &str, current: &str) -> bool {
    let (Some(candidate_parsed), Some(current_parsed)) =
        (parse_version(candidate), parse_version(current))
    else {
        // Unparseable tags fall back to plain inequality so the user can still act.
        return candidate.trim() != current.trim();
    };
    let len = candidate_parsed.len().max(current_parsed.len());
    for i in 0..len {
        let a = candidate_parsed.get(i).copied().unwrap_or(0);
        let b = current_parsed.get(i).copied().unwrap_or(0);
        if a != b {
            return a > b;
        }
    }
    false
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

fn extract_binary_from_zip(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).context("release asset is not a zip")?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).context("failed to read zip entry")?;
        if !entry.is_file() {
            continue;
        }
        let name = match entry.name() {
            Ok(name) => name.to_string(),
            Err(_) => continue,
        };
        let file_name = name.rsplit(['/', '\\']).next().unwrap_or(&name).to_string();
        if file_name == "hatboo" || file_name == "hatboo.exe" {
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
    bail!("no hatboo binary found inside the release asset")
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

pub async fn update(check_only: bool, _canary: bool, _reconfigure: bool) -> Result<()> {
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
        println!(
            "If the repository is private, set GITHUB_TOKEN or GH_TOKEN before running `hatboo update`."
        );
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
    let Some(asset) = release
        .assets
        .iter()
        .find(|a| a.name == asset_name || a.name.ends_with(".exe"))
    else {
        println!("No prebuilt asset named '{asset_name}' was attached to this release.");
        return Ok(());
    };

    if check_only {
        println!("Download asset: {}", asset.browser_download_url);
        println!("Run `hatboo update` without --check to install it.");
        return Ok(());
    }

    if token.is_none() {
        bail!(
            "This repository is private: set GITHUB_TOKEN or GH_TOKEN to download release assets."
        );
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

    let binary = if asset.name.ends_with(".zip") {
        extract_binary_from_zip(&bytes)?
    } else {
        bytes.to_vec()
    };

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
    fn parses_plain_and_prefixed_versions() {
        assert_eq!(parse_version("1.2.3"), Some(vec![1, 2, 3]));
        assert_eq!(parse_version("v1.2.3"), Some(vec![1, 2, 3]));
        assert_eq!(parse_version("v0.1.0-rc.1"), Some(vec![0, 1, 0]));
        assert_eq!(parse_version("nope"), None);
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
    fn extracts_binary_from_nested_zip_entry() {
        use std::io::Write;
        let mut buf = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
            let options: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default();
            writer.start_file("nested/hatboo.exe", options).unwrap();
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
    fn backup_path_appends_old_suffix() {
        let path = backup_path(Path::new("C:/tools/hatboo.exe"));
        assert!(path.to_string_lossy().ends_with("hatboo.exe.old"));
    }
}
