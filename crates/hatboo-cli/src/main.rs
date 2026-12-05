#![recursion_limit = "256"]

use anyhow::Result;
use hatboo_cli::cli::cli;

/// Enable ANSI/VT escape sequence processing on Windows Console Host.
///
/// Without this, spinners and progress bars from cliclack/indicatif render as
/// repeated new lines instead of updating in place, because Windows Console Host
/// does not process ANSI escapes by default.
#[cfg(windows)]
fn enable_windows_vt_processing() {
    // colors_supported() has the side effect of calling SetConsoleMode with
    // ENABLE_VIRTUAL_TERMINAL_PROCESSING on the underlying console handle.
    let _ = console::Term::stdout().features().colors_supported();
    let _ = console::Term::stderr().features().colors_supported();
}

async fn run() -> Result<()> {
    if let Err(e) = hatboo_cli::logging::setup_logging(None) {
        eprintln!("Warning: Failed to initialize logging: {}", e);
    }

    #[cfg(feature = "online-model-meta")]
    hatboo::model_catalog::initialize();

    let result = cli().await;

    #[cfg(feature = "otel")]
    if hatboo::otel::otlp::is_otlp_initialized() {
        hatboo::otel::otlp::shutdown_otlp();
    }

    result
}

fn main() -> Result<()> {
    // Canonical `HATBOO_*` variables are mirrored into the legacy `GOOSE_*`
    // names before any thread reads the environment.
    hatboo::config::env_compat::promote_hatboo_prefix();
    // Bring data written by the pre-rebrand Goose directories along on first run.
    hatboo::config::paths::migrate_legacy_dirs();

    #[cfg(windows)]
    enable_windows_vt_processing();

    // Remove the previous binary left behind by an in-place self-update.
    // Must run before any long-lived work so a locked leftover is retried next launch.
    #[cfg(feature = "update")]
    hatboo_cli::commands::update::cleanup_stale_backup();

    let handle = std::thread::Builder::new()
        .name("hatboo-cli-main".to_string())
        .stack_size(8 * 1024 * 1024)
        .spawn(|| {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Failed to build Tokio runtime");
            runtime.block_on(run())
        })
        .map_err(|e| anyhow::anyhow!("Failed to spawn hatboo-cli main thread: {}", e))?;

    handle
        .join()
        .map_err(|_| anyhow::anyhow!("hatboo-cli main thread panicked"))?
}
