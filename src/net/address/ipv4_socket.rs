use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, ToSocketAddrs};

use crate::net::address::ipv4::Ipv4Address;

pub struct Ipv4SocketAddress {
    ip: Ipv4Address,
    port: u16,
}

impl Ipv4SocketAddress {
    pub fn new(ip: Ipv4Address, port: u16) -> Self {
        Self { ip, port }
    }
}

impl ToSocketAddrs for Ipv4SocketAddress {
    type Iter = std::iter::Once<SocketAddr>;

    fn to_socket_addrs(&self) -> std::io::Result<Self::Iter> {
        let ip = Ipv4Addr::from(self.ip);
        let port = self.port;

        let socket_addr = SocketAddr::V4(SocketAddrV4::new(ip, port));
        Ok(std::iter::once(socket_addr))
    }
}
