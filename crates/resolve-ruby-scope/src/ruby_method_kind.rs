//! `RubyMethodKind`: which of a Ruby class's two same-named methods a call reaches.

/// Which of a Ruby class's two methods of one name a call reaches (fork `RubyMethodKind`,
/// `name-matcher.ts:31112-31119`): a call on the class (`Widget.build`) its class method, `def self.build` or one in
/// `class << self`; a call on an instance (`widget.build`) its instance method, `def build`. Both share one qualified
/// name, `Widget::build`, and only `is_static` tells them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RubyMethodKind {
    Class,
    Instance,
}
