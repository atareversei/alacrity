// TODO: implement ipv6 address parsing
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Ipv6Address(u128);

impl Ipv6Address {
    pub fn new_from_string(address: &str) -> Result<Self, String> {
        return Ok(Self(0));
    }
}
