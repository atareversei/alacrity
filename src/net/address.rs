pub mod ipv4;
pub mod ipv4_socket;
pub mod ipv6;
pub mod regular;

use ipv4::Ipv4Address;
use ipv6::Ipv6Address;

#[derive(Debug, PartialEq, Clone)]
pub enum Host {
    IPv4(Ipv4Address),
    IPv6(Ipv6Address),
    Regular(String),
}
