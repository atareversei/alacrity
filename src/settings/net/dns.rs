use crate::net::address::{ipv4::Ipv4Address, ipv4_socket::Ipv4SocketAddress};

const DNS_SERVER_PORT: u16 = 53;

pub struct DnsSettings {
    primary_dns_server: Ipv4SocketAddress,
    secodary_dns_server: Ipv4SocketAddress,
}

impl DnsSettings {
    pub fn new() -> Self {
        // 1. read user settings file
        // todo
        // 2. if not available, read os
        // todo
        // 3. if not available, use default
        DnsSettings::get_alacrity_defaults()
    }

    fn get_alacrity_defaults() -> Self {
        Self {
            primary_dns_server: Ipv4SocketAddress::new(
                Ipv4Address::new_from_string("8.8.8.8").expect("valid ipv4"),
                DNS_SERVER_PORT,
            ),
            secodary_dns_server: Ipv4SocketAddress::new(
                Ipv4Address::new_from_string("9.9.9.9").expect("valid ipv4"),
                DNS_SERVER_PORT,
            ),
        }
    }

    pub fn get_primary_address(&self) -> &Ipv4SocketAddress {
        return &self.primary_dns_server;
    }

    pub fn get_secondary_address(&self) -> &Ipv4SocketAddress {
        return &self.secodary_dns_server;
    }
}
