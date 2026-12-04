use anyhow::{bail, Context, Result};
use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use serde::Deserialize;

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

pub async fn update(_canary: bool, _reconfigure: bool) -> Result<()> {
    let Some(endpoint) = UPDATE_ENDPOINT else {
        println!("Hatboo self-update is disabled.");
        return Ok(());
    };

    let current_version = env!("CARGO_PKG_VERSION");
    println!("Checking for Hatboo updates (current: v{current_version})...");

    let client = reqwest::Client::new();
    let mut req = client
        .get(endpoint)
        .header(USER_AGENT, format!("hatboo/{current_version}"))
        .header(ACCEPT, "application/vnd.github+json");

    // Support private GitHub repos via GITHUB_TOKEN or GH_TOKEN.
    if let Ok(token) = std::env::var("GITHUB_TOKEN").or_else(|_| std::env::var("GH_TOKEN")) {
        if !token.trim().is_empty() {
            req = req.header(AUTHORIZATION, format!("Bearer {}", token.trim()));
        }
    }

    let resp = req
        .send()
        .await
        .context("Failed to reach Hatboo release endpoint")?;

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

    let latest = release.tag_name.trim_start_matches('v');
    if latest == current_version {
        println!("Hatboo v{current_version} is already up to date.");
        return Ok(());
    }

    let asset_name = expected_asset_name();
    println!(
        "New version available: {} (current: v{current_version})",
        release.tag_name
    );
    if let Some(asset) = release
        .assets
        .iter()
        .find(|a| a.name == asset_name || a.name.ends_with(".exe"))
    {
        println!("Release page: {}", release.html_url);
        println!("Download asset: {}", asset.browser_download_url);
    } else {
        println!("Release page: {}", release.html_url);
        println!("No prebuilt asset named '{asset_name}' was attached to this release.");
    }

    Ok(())
}
