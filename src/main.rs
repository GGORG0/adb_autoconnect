#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::future::pending;

use color_eyre::Result;
use tracing::{debug, error, level_filters::LevelFilter};
use tracing_error::ErrorLayer;
use tracing_subscriber::{fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{adb::AdbHost, mdns::run_mdns, tray::run_tray};

mod adb;
mod events;
mod mdns;
mod tray;

fn main() -> Result<()> {
    color_eyre::install()?;
    init_tracing()?;

    std::thread::spawn(|| {
        if let Err(e) = async_main() {
            error!(error=?e, "The async main function paniced");
            std::process::exit(1);
        }
    });

    run_tray()?;
    Ok(())
}

#[tokio::main]
async fn async_main() -> Result<()> {
    debug!("Async main started");

    let adb_host = AdbHost::default();

    let _daemon = run_mdns(adb_host).await?;

    pending::<()>().await;
    Ok(())
}

fn init_tracing() -> Result<()> {
    tracing_subscriber::Registry::default()
        .with(tracing_subscriber::fmt::layer().with_span_events(FmtSpan::NEW | FmtSpan::CLOSE))
        .with(ErrorLayer::default())
        .with(
            tracing_subscriber::EnvFilter::builder()
                .with_default_directive(if cfg!(debug_assertions) {
                    LevelFilter::DEBUG.into()
                } else {
                    LevelFilter::INFO.into()
                })
                .from_env()?,
        )
        .try_init()?;

    Ok(())
}
