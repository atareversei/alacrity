use crate::settings::net::dns::DnsSettings;

pub mod dns;

pub struct NetSettings {
    pub dns: DnsSettings,
}
