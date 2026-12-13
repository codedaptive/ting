//! `GoTyped`: the type a Go value has, or why it has none the project declares.

use resolve_go_types::GoTypeText;

/// The fork's `GoTyped` (`src/resolution/name-matcher.ts:26822-26828`): `Some(Some(t))` for a type, `Some(None)` (the
/// fork's null) for a value of a type from outside the project or a predeclared one, which has no field or method the
/// project declares, and `None` (undefined) when that can't be read.
pub type GoTyped = Option<Option<GoTypeText>>;
