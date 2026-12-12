pub mod ipv4;
pub mod ipv6;
pub mod regular;

use ipv4::IPv4Address;
use ipv6::IPv6Address;

#[derive(Debug, PartialEq, Clone)]
pub enum Host {
    IPv4(IPv4Address),
    IPv6(IPv6Address),
    Regular(String),
}
