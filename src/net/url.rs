pub mod scheme;

use crate::net::address::{ipv4::IPv4Address, ipv6::IPv6Address};

use super::address::Host;
use scheme::Scheme;

#[derive(Debug)]
pub struct Url {
    scheme: Scheme,
    host: Host,
    port: Option<u16>,
    path: Option<String>,
    query: Option<String>,
    fragment: Option<String>,
}

impl Url {
    pub fn new(url: &str) -> Result<Url, UrlError> {
        let (scheme, remainder) = url.split_once("://").ok_or(UrlError::InvalidScheme)?;
        let scheme = Scheme::validate(scheme)?;

        let (authority, remainder) = Url::split_authrotiy(remainder)?;
        let (host, port) = Url::parse_authority(authority)?;
        let (path, query, fragment) = Url::parse_components(remainder)?;

        Ok(Self {
            scheme,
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

#[derive(Debug)]
pub enum UrlError {
    InvalidScheme,
    InvalidHost(String),
    InvalidPort(String),
    InvalidStructure(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_simple() {
        let url = Url::new("http://example.com").unwrap();
        assert_eq!(url.scheme, Scheme::Http);
        assert_eq!(url.host, Host::Regular("example.com".to_string()));
    }

    #[test]
    fn regular_complex() {
        let url = Url::new("https://www.example.com:443/about?id=12&agent=alc#who_are_we").unwrap();
        assert_eq!(url.scheme, Scheme::Https);
        assert_eq!(url.host, Host::Regular("www.example.com".to_string()));
        assert_eq!(url.port, Some(443));
        assert_eq!(url.path, Some("/about".to_string()));
        assert_eq!(url.query, Some("?id=12&agent=alc".to_string()));
        assert_eq!(url.fragment, Some("#who_are_we".to_string()));
    }

    #[test]
    fn regular_bare() {
        let url = Url::new("http://example.com/?#").unwrap();
        assert_eq!(url.scheme, Scheme::Http);
        assert_eq!(url.host, Host::Regular("example.com".to_string()));
        assert_eq!(url.path, Some("/".to_string()));
        assert_eq!(url.query, Some("?".to_string()));
        assert_eq!(url.fragment, Some("#".to_string()));

        let url = Url::new("http://example.com?#").unwrap();
        assert_eq!(url.path, None);
        assert_eq!(url.query, Some("?".to_string()));
        assert_eq!(url.fragment, Some("#".to_string()));
    }

    #[test]
    fn faulty_scheme() {
        let url = Url::new("example.com");
        assert!(url.is_err());

        let url = Url::new("random_scheme://example.com");
        assert!(url.is_err());

        let url = Url::new("wrong_structure::/example.com");
        assert!(url.is_err());
    }

    #[test]
    fn faulty_host() {
        let url = Url::new("http://[aa::bb:32");
        assert!(url.is_err());

        let url = Url::new("http://[aa::bb]:32:46");
        assert!(url.is_err());
    }

    #[test]
    fn faulty_port() {
        let url = Url::new("http://example.com:");
        assert!(url.is_err());

        let url = Url::new("http://exmaple.com:port");
        assert!(url.is_err());
    }

    #[test]
    fn ipv4_hosts() {
        let url = Url::new("http://0.0.0.245:22/about?id=10#test").unwrap();
        assert_eq!(url.scheme, Scheme::Http);
        assert_eq!(url.host, Host::IPv4(IPv4Address::new(245)));
        assert_eq!(url.port, Some(22));
        assert_eq!(url.path, Some("/about".to_string()));
        assert_eq!(url.query, Some("?id=10".to_string()));
        assert_eq!(url.fragment, Some("#test".to_string()));
    }

    #[test]
    fn ipv4_like_host_falls_through_to_regular() {
        let url = Url::new("http://0.0.0.2c:22/about?id=10#test").unwrap();
        assert_eq!(url.scheme, Scheme::Http);
        assert_eq!(url.host, Host::Regular("0.0.0.2c".to_string()));
        assert_eq!(url.port, Some(22));
        assert_eq!(url.path, Some("/about".to_string()));
        assert_eq!(url.query, Some("?id=10".to_string()));
        assert_eq!(url.fragment, Some("#test".to_string()));
    }
}
