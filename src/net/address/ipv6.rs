// TODO: implement ipv6 address parsing
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct IPv6Address(u128);

impl IPv6Address {
    pub fn new_from_string(address: &str) -> Result<Self, String> {
        return Ok(Self(0));
    }
}
