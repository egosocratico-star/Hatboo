use anyhow::Result;
use console::style;
use hatboo::config::{get_all_extensions, Config, ExtensionConfig};

use crate::commands::update::UPDATE_ENDPOINT;
use crate::session::build_session;
use crate::session::SessionBuilderConfig;

pub async fn handle_doctor(privacy: bool) -> Result<()> {
    if privacy {
        return print_privacy_audit();
    }

    let mut session = build_session(SessionBuilderConfig {
        no_session: true,
        interactive: true,
        ..Default::default()
    })
    .await;

    session.interactive(Some("/doctor".to_string())).await
}

fn print_privacy_audit() -> Result<()> {
    let config = Config::global();

    println!("{}", style("Hatboo Privacy & Egress Audit").cyan().bold());
    println!();

    #[cfg(feature = "telemetry")]
    let telemetry_status = match hatboo::telemetry::TELEMETRY_ENDPOINT {
        None => style("DISABLED (TELEMETRY_ENDPOINT = None)")
            .green()
            .to_string(),
        Some(url) => style(format!("ENABLED -> {url}")).yellow().to_string(),
    };
    #[cfg(not(feature = "telemetry"))]
    let telemetry_status = style("DISABLED (feature compiled out)").green().to_string();

    let update_status = match UPDATE_ENDPOINT {
        None => style("DISABLED (UPDATE_ENDPOINT = None)")
            .green()
            .to_string(),
        Some(url) => style(format!("ENABLED -> {url}")).yellow().to_string(),
    };

    let provider = config
        .get_goose_provider()
        .unwrap_or_else(|_| "<not configured>".to_string());
    let model = config
        .get_goose_model()
        .unwrap_or_else(|_| "<not configured>".to_string());
    let is_local_provider = matches!(
        provider.to_lowercase().as_str(),
        "ollama" | "local-inference" | "lmstudio" | "llama-cpp" | "ramalama"
    );

    println!("  Telemetry:    {telemetry_status}");
    println!("  Auto-Update:  {update_status}");
    println!(
        "  Provider:     {} ({})",
        provider,
        if is_local_provider {
            style("local").green()
        } else if provider == "<not configured>" {
            style("unconfigured").dim()
        } else {
            style("remote API").yellow()
        }
    );
    println!("  Model:        {model}");

    let extensions = get_all_extensions();
    let enabled_remote: Vec<_> = extensions
        .into_iter()
        .filter(|e| e.enabled)
        .filter_map(|e| match &e.config {
            ExtensionConfig::External(transport) => {
                serde_json::to_value(transport).ok().and_then(|v| {
                    v.get("uri")
                        .and_then(|u| u.as_str())
                        .map(|uri| (e.config.name(), uri.to_string()))
                })
            }
            _ => None,
        })
        .collect();

    if enabled_remote.is_empty() {
        println!(
            "  Remote MCPs:  {}",
            style("NONE (only local/builtin extensions enabled)").green()
        );
    } else {
        println!("  Remote MCPs:");
        for (name, uri) in enabled_remote {
            println!("    - {} -> {}", name, style(uri).yellow());
        }
    }

    Ok(())
}
