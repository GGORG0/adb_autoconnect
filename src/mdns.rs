use color_eyre::Result;
use mdns_sd::{ServiceDaemon, ServiceEvent};
use tokio::select;
use tracing::{error, info};

use crate::events::handle_event;

const ADB_CONNECT_SERVICE: &str = "_adb-tls-connect._tcp.local.";
const ADB_PAIRING_SERVICE: &str = "_adb-tls-pairing._tcp.local.";

#[derive(Debug)]
pub enum MdnsEvent {
    Connect(ServiceEvent),
    Pairing(ServiceEvent),
}

pub async fn init_mdns() -> Result<ServiceDaemon> {
    let daemon = ServiceDaemon::new()?;

    let connect_receiver = daemon.browse(ADB_CONNECT_SERVICE)?;
    let pairing_receiver = daemon.browse(ADB_PAIRING_SERVICE)?;

    info!("mDNS browsing started");

    tokio::spawn(async move {
        loop {
            select! {
                event = connect_receiver.recv_async() => {
                    let event = event.unwrap_or_else(|e| {
                        error!(error=?e, "mDNS connection browsing channel closed unexpectedly");
                        std::process::exit(1);
                    });
                    handle_event(MdnsEvent::Connect(event)).await.unwrap_or_else(|e| {
                        error!(error=?e, "Failed to handle mDNS connect event");
                    });
                }
                event = pairing_receiver.recv_async() => {
                    let event = event.unwrap_or_else(|e| {
                        error!(error=?e, "mDNS pairing browsing channel closed unexpectedly");
                        std::process::exit(1);
                    });
                    handle_event(MdnsEvent::Pairing(event)).await.unwrap_or_else(|e| {
                        error!(error=?e, "Failed to handle mDNS pairing event");
                    });
                }
            }
        }
    });

    Ok(daemon)
}
