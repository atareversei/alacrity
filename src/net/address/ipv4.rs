#[derive(Debug, PartialEq, Clone, Copy)]
pub struct IPv4Address(u32);

impl IPv4Address {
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

        Ok(IPv4Address(addr))
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn handles_string_input_correctly() {
        let ipv4 = IPv4Address::new_from_string("0.0.0.0").unwrap();
        assert_eq!(ipv4.0, 0);
        let ipv4 = IPv4Address::new_from_string("192.168.1.1").unwrap();
        assert_eq!(ipv4.0, 3_232_235_777);
        let ipv4 = IPv4Address::new_from_string("255.255.255.255").unwrap();
        assert_eq!(ipv4.0, 0xFFFFFFFF);
    }

    #[test]
    fn handles_faulty_strings() {
        let ipv4 = IPv4Address::new_from_string("www.exa.mple.co");
        assert!(ipv4.is_err());
        let ipv4 = IPv4Address::new_from_string("192.168.340.2");
        assert!(ipv4.is_err());
        let ipv4 = IPv4Address::new_from_string("192.169.244.21.21");
        assert!(ipv4.is_err());
    }
}
