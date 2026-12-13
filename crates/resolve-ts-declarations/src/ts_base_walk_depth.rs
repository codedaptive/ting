//! `TS_BASE_WALK_DEPTH`: how far up a TS/JS class's supertypes the this-field walks go.

/// How many classes up its supertypes a TS/JS class's fields (`ts_field_line_through_bases`), a field type's
/// methods (`ts_method_up_chain`) and a field initializer's wrapper methods (`ts_class_methods`) are looked for (fork
/// `TS_BASE_WALK_DEPTH`, `name-matcher.ts:30488`): the fork's comment (:30481-30487) counts `Disposable`, which
/// declares `_register`, up to eight classes above vscode's editors; its example chain shows the last four,
/// `… extends EditorPane extends Composite extends Component extends Themable extends Disposable`. The class at this
/// depth is still read; its bases are not.
pub const TS_BASE_WALK_DEPTH: usize = 10;
