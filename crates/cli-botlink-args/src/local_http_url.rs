//! An HTTP URL of the Ting server on this machine.

/// A `--http` URL already checked to name this machine's loopback (`LocalHttpUrl::parse`): its host as written
/// (`127.0.0.1` or `localhost`, lower case), its port and its path (with any `?query`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalHttpUrl {
    pub host: String,
    pub port: u16,
    pub path: String,
}
