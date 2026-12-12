use std::net::UdpSocket;

use crate::net::address::Host;
use crate::net::address::ipv4::Ipv4Address;
use crate::net::address::ipv6::Ipv6Address;
use crate::net::url::remote_url::RemoteUrl;
use crate::settings::net::dns::DnsSettings;
use rand::Rng;

const MAX_SUB_DOMAIN_NAME_LENGTH: usize = 63;

pub struct DnsClient<'s> {
    settings: &'s DnsSettings,
}

impl<'s> DnsClient<'s> {
    pub fn new(settings: &'s DnsSettings) -> Self {
        Self { settings }
    }

    pub fn query_a(
        &self,
        url: &RemoteUrl,
        options: &DnsQueryOptions,
    ) -> Result<Vec<Ipv4Address>, DnsClientError> {
        match url.host.clone() {
            Host::IPv4(ipv4) => Ok(vec![ipv4]),
            Host::IPv6(ipv6) => Err(DnsClientError::Ipv6ForQueryA),
            Host::Regular(url) => {
                let header = self.construct_header(options);
                let question = self.encode_question(&url)?;
                let mut query = Vec::with_capacity(header.len() + question.len());
                query.extend_from_slice(&header);
                query.extend_from_slice(&question);

                let socket =
                    UdpSocket::bind("127.0.0.1:0").map_err(|_| DnsClientError::ConnectionError)?;
                // todo: implement a networking layer maybe, implement retries.
                socket
                    .send_to(&query, self.settings.get_primary_address())
                    .map_err(|_| DnsClientError::ConnectionError)?;
                let mut buffer = [0; 1024];
                let (received, src) = socket
                    .recv_from(&mut buffer)
                    .map_err(|_| DnsClientError::ConnectionError)?;
                // todo: parse the response
                Err(DnsClientError::Ipv6ForQueryA)
            }
        }
    }

    pub fn query_aaaa(&self, url: RemoteUrl) -> Vec<Ipv6Address> {
        todo!("implement");
    }

    // Indices not sepecified are all zeros which have been set when the array
    // was first created. Resetting them was avoided in favor of performance.
    fn construct_header(&self, options: &DnsQueryOptions) -> [u8; 12] {
        let mut header = [0u8; 12];

        // id
        let mut rng = rand::rng();
        let id = rng.random::<u16>();
        header[0] = ((id >> 8) & 0xFF) as u8;
        header[1] = (id & 0xFF) as u8;

        // flags
        let qr = 0b0000_0000;
        let opcode = (options.opcode as u8) & 0b0111_1000;
        let rd = if options.recursion { 1 } else { 0 };
        header[2] = qr | opcode | rd;

        // qdcount
        header[5] = 1;

        // ancount and nscount are not relevant to a client
        // todo: arcount is used to implement DNSSEC

        header
    }

    fn encode_question(&self, domain_name: &str) -> Result<Vec<u8>, DnsClientError> {
        let mut question = vec![0u8; domain_name.len() + 1];
        let mut idx = 0;
        for sub in domain_name.split(".") {
            let len = sub.len();
            if len > MAX_SUB_DOMAIN_NAME_LENGTH {
                return Err(DnsClientError::SubDomainExceedingLength);
            };

            question[idx] = sub.len() as u8;
            idx += 1;
            sub.as_bytes().iter().copied().for_each(|c| {
                question[idx] = c;
                idx += 1;
            });
        }
        question.push(0);
        Ok(question)
    }
}

pub struct DnsQueryOptions {
    recursion: bool,
    opcode: DnsOpcode,
}

#[derive(Copy, Clone)]
pub enum DnsOpcode {
    Standard = 0,
    Reverse,
    Status,
}

impl DnsOpcode {}

#[derive(Debug)]
pub enum DnsClientError {
    Ipv6ForQueryA,
    Ipv4ForQueryAAAA,
    SubDomainExceedingLength,
    ConnectionError,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_header_construction() {
        let settings = DnsSettings::new();
        let client = DnsClient::new(&settings);
        let header = client.construct_header(&DnsQueryOptions {
            recursion: true,
            opcode: DnsOpcode::Standard,
        });
        assert_eq!(
            header[2..],
            vec![0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn query_question_encoding() {
        let settings = DnsSettings::new();
        let client = DnsClient::new(&settings);
        let question = client.encode_question("www.example.com").unwrap();
        assert_eq!(
            question,
            vec![
                0x03, 0x77, 0x77, 0x77, 0x07, 0x65, 0x78, 0x61, 0x6d, 0x70, 0x6c, 0x65, 0x03, 0x63,
                0x6f, 0x6d, 0x00
            ]
        );
    }
}
