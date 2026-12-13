//! JavaScript object literals read from a holder's text (fork name-matcher.ts:15391-15560): which languages declare
//! callable members in them (`is_object_literal_language`), a holder's own text (`holder_extent`), the own property
//! that names a member (`object_literal_property`), whether one node's range lies inside another's (`range_within`), a
//! 1-based line's text (`line_at`), and `container.member` found by containment in the literal
//! (`resolve_object_literal_member`).

mod holder_extent;
mod is_object_literal_language;
mod line_at;
mod object_literal_property;
mod range_within;
mod resolve_object_literal_member;
pub use holder_extent::holder_extent;
pub use is_object_literal_language::is_object_literal_language;
pub use line_at::line_at;
pub use object_literal_property::object_literal_property;
pub use range_within::range_within;
pub use resolve_object_literal_member::resolve_object_literal_member;
