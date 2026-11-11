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

        let has_path = remainder.find("/");
        let has_query = remainder.find("?");
        let has_fragment = remainder.find("#");

        let (authority, remainder) = match (has_path, has_query, has_fragment) {
            (Some(p), _, _) => url.split_at(p),
            (None, Some(q), Some(f)) => {
                if q < f {
                    url.split_at(q)
                } else {
                    return Err(UrlError::InvalidStructure(
                        "fragment `#` is placed before query `?`".to_string(),
                    ));
                }
            }
            (None, Some(q), None) => url.split_at(q),
            (None, None, Some(f)) => url.split_at(f),
            (None, None, None) => (remainder, ""),
        };

        let (host, port) = Host::validate(authority)?;

        let (path, query, fragment) = match (has_path, has_query, has_fragment) {
            (Some(p), Some(q), Some(f)) => (
                Some(remainder[p..q].to_string()),
                Some(remainder[q..f].to_string()),
                Some(remainder[f..].to_string()),
            ),
            (Some(p), Some(q), None) => (
                Some(remainder[p..q].to_string()),
                Some(remainder[q..].to_string()),
                None,
            ),
            (Some(p), None, Some(f)) => (
                Some(remainder[p..f].to_string()),
                None,
                Some(remainder[f..].to_string()),
            ),
            (Some(p), None, None) => (Some(remainder[p..].to_string()), None, None),
            (None, Some(q), Some(f)) => (
                None,
                Some(remainder[q..f].to_string()),
                Some(remainder[f..].to_string()),
            ),
            (None, Some(q), None) => (None, Some(remainder[q..].to_string()), None),
            (None, None, Some(f)) => (None, None, Some(remainder[f..].to_string())),
            (None, None, None) => (None, None, None),
        };

        Ok(Self {
            scheme,
            host,
            port,
            path,
            query,
            fragment,
        })
    }
}

#[derive(Debug, PartialEq)]
pub enum Host {
    Ipv4(u32),
    Ipv6(u128),
    Regular(String),
}

impl Host {
    fn validate(authority: &str) -> Result<(Host, Option<u16>), UrlError> {
        if let Some(ipv6) = authority.strip_prefix("[") {
            // TODO: implement ipv6 address parsing
            unimplemented!();
            match ipv6.split_once("]") {
                _ => {
                    return Err(UrlError::InvalidStructure(format!(
                        "Invalid IPv6 host structure: {}",
                        authority
                    )));
                }
            }
        } else {
            match authority.split_once(":") {
                Some((host, port)) => {
                    let Ok(port) = port.parse::<u16>() else {
                        return Err(UrlError::InvalidPort(format!("Invalid port: {}", port)));
                    };
                    return Ok((Host::Regular(host.to_string()), Some(port)));
                }
                None => Ok((Host::Regular(authority.to_string()), None)),
            }
        }
    }
}

#[derive(Debug)]
pub enum Scheme {
    Http,
    Https,
    Data,
}

impl Scheme {
    fn validate(scheme: &str) -> Result<Self, UrlError> {
        match scheme {
            "http" => Ok(Scheme::Http),
            "https" => Ok(Scheme::Https),
            "data" => Ok(Scheme::Data),
            _ => Err(UrlError::InvalidScheme),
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
    fn regular() {
        let url = Url::new("http://example.com");
        println!("{:?}", url);
        let url = url.unwrap();
        assert_eq!(url.host, Host::Regular("example.com".to_string()));
    }
}
