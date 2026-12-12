use std::net::Ipv4Addr;

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Ipv4Address(u32);

impl Ipv4Address {
    pub fn new(address: u32) -> Self {
        Self(address)
    }

    pub fn new_from_string(address: &str) -> Result<Self, String> {
        if address.len() > 15 {
            return Err(format!("IPv4 Address has wrong structure: {address}"));
        };
        let mut addr: u32 = 0;
        let mut parts = address.split(".");
        if parts.clone().count() != 4 {
            return Err(format!("IPv4 Address has wrong structure: {address}"));
        };
        while let Some(part) = parts.next() {
            let Ok(octet) = part.parse::<u8>() else {
                return Err(format!("IPv4 Address has wrong structure: {address}"));
            };
            addr = addr << 8;
            addr |= octet as u32;
        }

        Ok(Ipv4Address(addr))
    }
}

// I intend to use my onw custom implementations of Ipv4 and Ipv6,
// but other stdlib functions accept the, ah "standard", variant.
// So I have to convert back and forth too keep the experiments
// going.
impl From<Ipv4Address> for Ipv4Addr {
    fn from(address: Ipv4Address) -> Self {
        Ipv4Addr::from(address.0)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn handles_string_input_correctly() {
        let ipv4 = Ipv4Address::new_from_string("0.0.0.0").unwrap();
        assert_eq!(ipv4.0, 0);
        let ipv4 = Ipv4Address::new_from_string("192.168.1.1").unwrap();
        assert_eq!(ipv4.0, 3_232_235_777);
        let ipv4 = Ipv4Address::new_from_string("255.255.255.255").unwrap();
        assert_eq!(ipv4.0, 0xFFFFFFFF);
    }

    #[test]
    fn handles_faulty_strings() {
        let ipv4 = Ipv4Address::new_from_string("www.exa.mple.co");
        assert!(ipv4.is_err());
        let ipv4 = Ipv4Address::new_from_string("192.168.340.2");
        assert!(ipv4.is_err());
        let ipv4 = Ipv4Address::new_from_string("192.169.244.21.21");
        assert!(ipv4.is_err());
    }
}
