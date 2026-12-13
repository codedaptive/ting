//! Shared strategies used by the registered languages.

use resolve_base_model::types::ResolvedRef;

/// Shared searches available after the language has examined the receiver.
pub struct Searches<'a> {
    /// Source line retained from an unread declaration.
    pub binding_line: Option<usize>,
    /// Look up a class named by the receiver.
    pub class: &'a dyn Fn() -> Option<ResolvedRef>,
    /// Try a declared receiver type. An outer None leaves guesses open.
    pub typed: &'a dyn Fn(&str, &str) -> Option<Option<ResolvedRef>>,
    /// Guess by class, capitalized receiver and finally method name.
    pub guess: &'a dyn Fn(&str, &str, bool) -> Option<ResolvedRef>,
    /// Search by the class name alone.
    pub by_class: &'a dyn Fn(&str, &str) -> Option<ResolvedRef>,
    /// Try the capitalized receiver.
    pub capitalized: &'a dyn Fn(&str, &str) -> Option<ResolvedRef>,
    /// Try the method name alone.
    pub by_method: &'a dyn Fn(&str, &str) -> Option<ResolvedRef>,
}

impl Searches<'_> {
    /// Try a dotted declaration first. A decided miss suppresses both weaker searches.
    pub fn on_member(&self, split: Option<(&str, &str, bool)>, try_class: bool) -> Option<ResolvedRef> {
        if let Some((owner, method, true)) = split {
            if let Some(answer) = (self.typed)(owner, method) {
                return answer;
            }
        }
        if try_class {
            if let Some(found) = (self.class)() {
                return Some(found);
            }
        }
        let (owner, method, dotted) = split?;
        (self.guess)(owner, method, dotted)
    }
}
