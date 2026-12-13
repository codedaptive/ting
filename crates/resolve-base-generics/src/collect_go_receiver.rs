//! `collect_go_receiver`: the type parameters a Go method repeats in its receiver.

use std::sync::OnceLock;

use regex::Regex;

use super::collect_parameters::collect_parameters;
use super::declared_parameters::DeclaredParameters;

/// A method of a generic type declares the type's parameters again in its receiver: `func (p *Pool[T]) Get() T`,
/// `func (LazyLoader[K, V]) ...`.
pub(super) fn collect_go_receiver(head: &str, names: &mut DeclaredParameters) {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    let pattern = PATTERN.get_or_init(|| {
        Regex::new(
            r"^\s*func\s*\(\s*(?:[A-Za-z_][A-Za-z0-9_]*\s+)?\*?\s*[A-Za-z_][A-Za-z0-9_]*\s*\[",
        )
        .expect("the Go receiver pattern is a valid regex")
    });
    if let Some(receiver) = pattern.find(head) {
        collect_parameters(head, receiver.end() - 1, names, false);
    }
}
