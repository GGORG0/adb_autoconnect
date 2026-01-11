use std::str::FromStr;

use color_eyre::Result;
use mdns_sd::{ServiceDaemon, ServiceEvent};
use tokio::select;
use tracing::{error, info};

use crate::{adb::AdbHost, events::handle_event};

const ADB_CONNECT_SERVICE: &str = "_adb-tls-connect._tcp.local.";
const ADB_PAIRING_SERVICE: &str = "_adb-tls-pairing._tcp.local.";

#[derive(Debug)]
pub enum MdnsAdbServiceType {
    Connect,
    Pairing,
}

impl FromStr for MdnsAdbServiceType {
    type Err = ();

    fn from_str(input: &str) -> std::result::Result<MdnsAdbServiceType, Self::Err> {
        match input {
            ADB_CONNECT_SERVICE => Ok(MdnsAdbServiceType::Connect),
            ADB_PAIRING_SERVICE => Ok(MdnsAdbServiceType::Pairing),
            _ => Err(()),
        }
    }
}

#[derive(Debug)]
pub struct MdnsServiceEvent {
    pub service_type: MdnsAdbServiceType,
    pub event: ServiceEvent,
}

pub async fn run_mdns(adb_host: AdbHost) -> Result<ServiceDaemon> {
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

                    let event = MdnsServiceEvent {
                        service_type: MdnsAdbServiceType::Connect,
                        event,
                    };

                    handle_event(event, &adb_host).await.unwrap_or_else(|e| {
                        error!(error=?e, "Failed to handle mDNS pairing event");
                    });
                }
                event = pairing_receiver.recv_async() => {
                    let event = event.unwrap_or_else(|e| {
                        error!(error=?e, "mDNS pairing browsing channel closed unexpectedly");
                        std::process::exit(1);
                    });

                    let event = MdnsServiceEvent {
                        service_type: MdnsAdbServiceType::Pairing,
                        event,
                    };

                    handle_event(event, &adb_host).await.unwrap_or_else(|e| {
                        error!(error=?e, "Failed to handle mDNS pairing event");
                    });
                }
            }
        }
    });

    Ok(daemon)
}
