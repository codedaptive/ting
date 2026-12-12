use super::package_manager_prefix_among::package_manager_prefix_among;
use std::path::Path;

const PREFIXES: [&str; 3] = ["/opt/homebrew", "/usr/local", "/home/linuxbrew/.linuxbrew"];

pub fn package_manager_prefix(exe: &Path) -> Option<&'static str> {
    package_manager_prefix_among(exe, &PREFIXES)
}
