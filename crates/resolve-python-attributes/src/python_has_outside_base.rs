//! Whether a Python class names a base from outside the project that could give it attributes.

use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_python_classes::python_class_base_names;
use resolve_python_module_scope::is_python_outside_module_name;

/// Bases that give a subclass no attributes: `ABC`, `Protocol`, an enum, an exception (fork `PYTHON_ATTRLESS_BASE`,
/// name-matcher.ts:28751-28752), `\w` ASCII.
static ATTRLESS_BASE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"^(?:ABC|Protocol|NamedTuple|TypedDict|Enum|IntEnum|StrEnum|Flag|IntFlag|[A-Za-z0-9_]*(?:Error|Exception|Warning))$",
    )
    .ok()
});

/// Whether `cls`'s own `class` line (`python_class_base_names`) names a base from outside the project
/// (`is_python_outside_module_name` of its first segment) whose last segment is no attribute-less base (fork
/// `pythonHasOutsideBase`, name-matcher.ts:28755-28759).
pub(crate) fn python_has_outside_base(cls: &Node, ctx: &dyn ResolutionContext) -> bool {
    python_class_base_names(cls, ctx)
        .iter()
        .filter(|b| {
            let last = b.rsplit('.').next().unwrap_or(b);
            !ATTRLESS_BASE.as_ref().is_some_and(|re| re.is_match(last))
        })
        .any(|b| is_python_outside_module_name(b.split('.').next().unwrap_or(b), &cls.file_path, ctx))
}
