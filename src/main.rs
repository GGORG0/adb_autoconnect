#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::future::pending;

use color_eyre::Result;
use tracing::{debug, error, level_filters::LevelFilter};
use tracing_error::ErrorLayer;
use tracing_subscriber::{fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{mdns::init_mdns, tray::init_tray};

mod mdns;
mod tray;
mod events;

fn main() -> Result<()> {
    color_eyre::install()?;
    init_tracing()?;

    std::thread::spawn(|| {
        if let Err(e) = async_main() {
            error!(error=?e, "The async main function paniced");
            std::process::exit(1);
        }
    });

    init_tray()?;
    Ok(())
}

#[tokio::main]
async fn async_main() -> Result<()> {
    debug!("Async main started");

    let _daemon = init_mdns().await?;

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
