use super::errors::UrlError;
use crate::net::address::{Host, ipv4::IPv4Address, ipv6::IPv6Address};

#[derive(Debug)]
pub struct RemoteUrl {
    pub secure: bool,
    pub host: Host,
    pub port: Option<u16>,
    pub path: Option<String>,
    pub query: Option<String>,
    pub fragment: Option<String>,
}

impl RemoteUrl {
    pub fn new(url: &str, secure: bool) -> Result<RemoteUrl, UrlError> {
        let (authority, remainder) = RemoteUrl::split_authrotiy(url)?;
        let (host, port) = RemoteUrl::parse_authority(authority)?;
        let (path, query, fragment) = RemoteUrl::parse_components(remainder)?;

        Ok(Self {
            secure,
            host,
            port,
            path: path.map(String::from),
            query: query.map(String::from),
            fragment: fragment.map(String::from),
        })
    }

    fn split_authrotiy(url: &str) -> Result<(&str, &str), UrlError> {
        match (url.find("/"), url.find("?"), url.find("#")) {
            (Some(p), _, _) => Ok(url.split_at(p)),
            (None, Some(q), Some(f)) => {
                if q < f {
                    return Ok(url.split_at(q));
                } else {
                    return Err(UrlError::InvalidStructure(
                        "fragment `#` is placed before query `?`".to_string(),
                    ));
                }
            }
            (None, Some(q), None) => Ok(url.split_at(q)),
            (None, None, Some(f)) => Ok(url.split_at(f)),
            (None, None, None) => Ok((url, "")),
        }
    }

    fn parse_authority(authority: &str) -> Result<(Host, Option<u16>), UrlError> {
        let mut host_until: Option<usize> = None;
        let mut has_ipv6_hints = false;
        let port_string: Option<&str> = match authority.find("]:") {
            Some(loc) => {
                host_until = authority.find("]:");
                has_ipv6_hints = true;
                Some(&authority[loc + 2..])
            }
            None => match authority.find(":") {
                Some(loc) => {
                    host_until = authority.find(":");
                    Some(&authority[loc + 1..])
                }
                None => None,
            },
        };
        let port: Option<u16> = match port_string {
            Some(p) => {
                let Ok(port) = p.parse::<u16>() else {
                    return Err(UrlError::InvalidPort(format!("Invalid port: {}", p)));
                };
                Some(port)
            }
            None => None,
        };

        let host_string: &str = match host_until {
            Some(loc) => &authority[..loc],
            None => authority,
        };

        if let Some(ipv6) = host_string.strip_prefix("[") {
            if !has_ipv6_hints {
                return Err(UrlError::InvalidStructure(format!(
                    "Invalid IPv6 host structure: {}",
                    authority
                )));
            }
            let ipv6 = IPv6Address::new_from_string(ipv6)
                .map_err(|err| UrlError::InvalidHost(err.to_string()))?;
            Ok((Host::IPv6(ipv6), port))
        } else {
            let ipv4_res = IPv4Address::new_from_string(host_string);
            match ipv4_res {
                Ok(ipv4) => Ok((Host::IPv4(ipv4), port)),
                Err(_) => Ok((Host::Regular(host_string.to_string()), port)),
            }
        }
    }

    fn parse_components(url: &str) -> Result<(Option<&str>, Option<&str>, Option<&str>), UrlError> {
        match (url.find("/"), url.find("?"), url.find("#")) {
            (Some(p), Some(q), Some(f)) => {
                Ok((Some(&url[p..q]), Some(&url[q..f]), Some(&url[f..])))
            }
            (Some(p), Some(q), None) => Ok((Some(&url[p..q]), Some(&url[q..]), None)),
            (Some(p), None, Some(f)) => Ok((Some(&url[p..f]), None, Some(&url[f..]))),
            (Some(p), None, None) => Ok((Some(&url[p..]), None, None)),
            (None, Some(q), Some(f)) => Ok((None, Some(&url[q..f]), Some(&url[f..]))),
            (None, Some(q), None) => Ok((None, Some(&url[q..]), None)),
            (None, None, Some(f)) => Ok((None, None, Some(&url[f..]))),
            (None, None, None) => Ok((None, None, None)),
        }
    }
}
