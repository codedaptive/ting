//! `destructures`: whether code binds a name in a destructuring pattern before an offset (4fdda779
//! callback-synthesizer.ts:2373-2390).

use crate::binding_element_at::binding_element_at;
use resolve_jsx_syntax::occurrences;
use resolve_jsx_syntax::pos;

/// Whether `src`, before byte `end`, binds `name` in a destructuring pattern: a declaration's (`const { Sidebar,
/// Footer } = excalidrawLib`, `const [Panel] = useState(…)`) or a parameter's (`({ children, Header }) =>`, `({
/// icon: Icon }) =>`), nested patterns included. A renamed key binds nothing (`{ footer: Footer }` binds
/// `Footer`), nor does a default value or a type literal after the pattern, and a declaration of `require(…)` or
/// `import(…)` binds the module's own export. `src` is code (`jsx_code`), so a bracket in a string is blank.
pub(crate) fn destructures(src: &str, name: &str, end: usize) -> bool {
    occurrences(src, name, 0, end).any(|at| binding_element_at(src, pos(at), pos(name.len())))
}
