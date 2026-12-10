#[derive(Debug)]
pub enum UrlError {
    InvalidScheme,
    InvalidHost(String),
    InvalidPort(String),
    InvalidStructure(String),
}
