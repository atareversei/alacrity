use crate::net::url::errors::UrlError;
use crate::net::url::remote_url::RemoteUrl;
use crate::net::url::scheme::Scheme;

pub mod errors;
pub mod remote_url;
pub mod scheme;

#[derive(Debug)]
pub enum Url {
    Http(RemoteUrl),
    File,
    Data,
}

impl Url {
    fn new(url: &str) -> Result<Url, UrlError> {
        let (scheme, remainder) = url.split_once("://").ok_or(UrlError::InvalidScheme)?;
        let scheme = Scheme::validate(scheme)?;
        let url = match scheme {
            Scheme::Http => Url::Http(RemoteUrl::new(remainder, false)?),
            Scheme::Https => Url::Http(RemoteUrl::new(remainder, true)?),
            Scheme::File => todo!("to be implemented"),
            Scheme::Data => todo!("to be implemented"),
        };
        Ok(url)
    }
}

#[cfg(test)]
mod tests {
    use crate::net::address::{Host, ipv4::IPv4Address};

    use super::*;

    #[test]
    fn regular_simple() {
        let url = Url::new("http://example.com").unwrap();
        let Url::Http(url) = url else {
            panic!("Expected HTTP URL");
        };
        assert_eq!(url.secure, false);
        assert_eq!(url.host, Host::Regular("example.com".to_string()));
    }

    #[test]
    fn regular_complex() {
        let url = Url::new("https://www.example.com:443/about?id=12&agent=alc#who_are_we").unwrap();
        let Url::Http(url) = url else {
            panic!("Expected HTTP URL");
        };
        assert_eq!(url.secure, true);
        assert_eq!(url.host, Host::Regular("www.example.com".to_string()));
        assert_eq!(url.port, Some(443));
        assert_eq!(url.path, Some("/about".to_string()));
        assert_eq!(url.query, Some("?id=12&agent=alc".to_string()));
        assert_eq!(url.fragment, Some("#who_are_we".to_string()));
    }

    #[test]
    fn regular_bare() {
        let url = Url::new("http://example.com/?#").unwrap();
        let Url::Http(url) = url else {
            panic!("Expected HTTP URL");
        };
        assert_eq!(url.host, Host::Regular("example.com".to_string()));
        assert_eq!(url.path, Some("/".to_string()));
        assert_eq!(url.query, Some("?".to_string()));
        assert_eq!(url.fragment, Some("#".to_string()));

        let url = Url::new("http://example.com?#").unwrap();
        let Url::Http(url) = url else {
            panic!("Expected HTTP URL");
        };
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
        let Url::Http(url) = url else {
            panic!("Expected HTTP URL");
        };
        assert_eq!(url.host, Host::IPv4(IPv4Address::new(245)));
        assert_eq!(url.port, Some(22));
        assert_eq!(url.path, Some("/about".to_string()));
        assert_eq!(url.query, Some("?id=10".to_string()));
        assert_eq!(url.fragment, Some("#test".to_string()));
    }

    #[test]
    fn ipv4_like_host_falls_through_to_regular() {
        let url = Url::new("http://0.0.0.2c:22/about?id=10#test").unwrap();
        let Url::Http(url) = url else {
            panic!("Expected HTTP URL");
        };
        assert_eq!(url.host, Host::Regular("0.0.0.2c".to_string()));
        assert_eq!(url.port, Some(22));
        assert_eq!(url.path, Some("/about".to_string()));
        assert_eq!(url.query, Some("?id=10".to_string()));
        assert_eq!(url.fragment, Some("#test".to_string()));
    }
}
