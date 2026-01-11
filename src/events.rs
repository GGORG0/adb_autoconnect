use color_eyre::{Result, eyre::ContextCompat};
use mdns_sd::ServiceEvent;
use tracing::{debug, info};

use crate::{
    adb::AdbHost,
    mdns::{MdnsAdbServiceType, MdnsServiceEvent},
};

pub async fn handle_event(
    MdnsServiceEvent {
        service_type,
        event,
    }: MdnsServiceEvent,
    adb_host: &AdbHost,
) -> Result<()> {
    match (service_type, event) {
        (_, ServiceEvent::SearchStarted(service)) => debug!("Started browsing mDNS for {service}"),

        (_, ServiceEvent::SearchStopped(service)) => debug!("Stopped browsing mDNS for {service}"),

        (MdnsAdbServiceType::Connect, ServiceEvent::ServiceResolved(service)) => {
            info!(service=?service, "Found new connectable ADB service");

            let ipv4_addr = *service
                .get_addresses_v4()
                .iter()
                .next()
                .wrap_err("IPv4 address not found")?; // TODO: support ipv6
            let port = service.get_port();

            adb_host
                .execute_host_command(format!("connect:{ipv4_addr}:{port}").as_str(), true, true)
                .await?;
        }

        (MdnsAdbServiceType::Connect, ServiceEvent::ServiceRemoved(mdns_type, name)) => {
            info!(mdns_type=?mdns_type, name=?name, "Removed connectable ADB service");
        }

        (MdnsAdbServiceType::Pairing, ServiceEvent::ServiceResolved(service)) => {
            info!(service=?service, "Found new pairable ADB service");
        }

        (MdnsAdbServiceType::Pairing, ServiceEvent::ServiceRemoved(mdns_type, name)) => {
            info!(mdns_type=?mdns_type, name=?name, "Removed pairable ADB service");
        }

        (service_type, event) => debug!(
            service_type=?service_type, event=?event, "Unhandled mDNS event"
        ),
    }

    Ok(())
}
