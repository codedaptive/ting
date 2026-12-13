//! `add_toml_http_entry`: append the HTTP form of the `ccting` entry to Codex's `config.toml` text.

use super::append_block::append_block;
use super::basic_string::basic_string;
use super::string_line::string_line;

/// `text` with the block reaching `url` appended, spaced as `append_block` spaces it: `url = "<url>"`, then
/// `env_http_headers = { "<header>" = "<variable>", ... }` in the order given, each header sent with the value of
/// the environment variable it names. Every value, header name and variable name is a TOML basic string.
pub fn add_toml_http_entry(text: &str, url: &str, env_headers: &[(&str, &str)]) -> String {
    let pairs: Vec<String> =
        env_headers.iter().map(|(header, variable)| format!("{} = {}", basic_string(header), basic_string(variable))).collect();
    let env_line = format!("env_http_headers = {{ {} }}", pairs.join(", "));
    append_block(text, &[&string_line("url", url), &env_line])
}
