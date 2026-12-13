//! `PhpSelfVia`: whose method a PHP `$this`/`self`/`static`/`parent` call names.

/// Whose method a `$this`/`self`/`static`/`parent` call names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhpSelfVia {
    /// `$this->m()`, `$this?->m()`, `self::m()`, `static::m()`: the enclosing class's own or inherited method.
    SelfOwn,
    /// `parent::m()`: an ancestor's.
    Parent,
}
