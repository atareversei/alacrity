use super::UrlError;

#[derive(Debug, PartialEq)]
pub enum Scheme {
    Http,
    Https,
    Data,
    File,
}

impl Scheme {
    pub fn validate(scheme: &str) -> Result<Self, UrlError> {
        match scheme {
            "http" => Ok(Scheme::Http),
            "https" => Ok(Scheme::Https),
            "data" => Ok(Scheme::Data),
            "file" => Ok(Scheme::File),
            _ => Err(UrlError::InvalidScheme),
        }
    }
}
