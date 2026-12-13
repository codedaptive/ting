//! `RubyMixins`: what one Ruby class or module declaration adds to its ancestors.

/// What one declaration of a Ruby class or module adds to its ancestors, each list in the order Ruby looks there
/// (fork `RubyMixins`, `name-matcher.ts:8906-8912`). Read by `ruby_mixins_of`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RubyMixins {
    pub prepended: Vec<String>,
    pub included: Vec<String>,
    pub extended: Vec<String>,
    pub superclass: Option<String>,
}
