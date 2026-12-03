use anyhow::Result;

/// Configure your own Hatboo release endpoint here when ready.
pub const UPDATE_ENDPOINT: Option<&str> = None;

pub async fn update(_canary: bool, _reconfigure: bool) -> Result<()> {
    match UPDATE_ENDPOINT {
        None => {
            println!("Hatboo self-update is not configured yet.");
            println!(
                "To enable updates, set `UPDATE_ENDPOINT` and implement your release fetch in `crates/hatboo-cli/src/commands/update.rs`."
            );
            Ok(())
        }
        Some(_endpoint) => {
            // Hook for custom Hatboo update downloader/verifier.
            Ok(())
        }
    }
}
