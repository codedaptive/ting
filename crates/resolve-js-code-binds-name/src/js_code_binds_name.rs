//! `js_code_binds_name`: whether a function's code binds a name before a line (4fdda779 name-matcher.ts:13719-13741).

use std::cell::RefCell;
use std::sync::{Arc, Weak};

use resolve_base_model::context::{file_lines, ResolutionContext};
use resolve_base_cache::lru_memo::LruMemo;
use shared_model::Node;

use crate::js_declares_name::js_declares_name;
use crate::js_function_code_through::js_function_code_through;
use crate::js_name_sites::js_name_sites;
use crate::js_parameter_list_names::js_parameter_list_names;

/// Answers one thread keeps. Each is a key and a bool, so the bound is generous: a minified bundle asks thousands of
/// times across a few functions, and an evicted answer costs only a scan of the (memoized) stripped function.
const KEEP: usize = 4096;

/// Whether the function's code in `file_path`, from its first line through `line` (a reference's, or a JSX tag's),
/// declares `name` with a plain `const`/`let`/`var`, or names it in a parameter list (never a control-flow head's
/// parentheses). Destructuring is not a declaration here: `const { t } = useI18n()` re-binds what a call returns
/// under the same name, which is the same-named function more often than not (name-matcher.ts:13732-13734). An
/// unreadable file binds nothing.
///
/// Each thread remembers the last `KEEP` answers, keyed by path, the function's start and end line, `line` and
/// `name`. The fork's `JS_CODE_BINDS` (name-matcher.ts:13717) keeps every answer, one unbounded map per context; the
/// `KEEP` bound is the port's. An entry holds a `Weak` to the file's lines it was computed from and is used only
/// when `ctx` hands out that very allocation again, so the answer is always the one these lines give: a changed file,
/// or a new context's lines, misses. The weak count keeps the allocation's address from being reused while the entry
/// lives, so the resolver's `clear_caches` need not clear this memo.
pub fn js_code_binds_name(
    name: &str,
    func: &Node,
    file_path: &str,
    line: u32,
    ctx: &dyn ResolutionContext,
) -> bool {
    thread_local! {
        static ANSWERS: RefCell<LruMemo<(Weak<[String]>, bool)>> = RefCell::new(LruMemo::new(KEEP));
    }
    let Some(lines) = file_lines(ctx, file_path) else {
        return false;
    };
    let key = format!("{file_path}\0{}\0{}\0{line}\0{name}", func.start_line, func.end_line);
    let hit = ANSWERS.with(|memo| memo.borrow_mut().get(&key));
    if let Some((witness, answer)) = hit {
        if std::ptr::addr_eq(Weak::as_ptr(&witness), Arc::as_ptr(&lines)) {
            return answer;
        }
    }
    let text = js_function_code_through(func, &lines, file_path, line);
    let sites = js_name_sites(&text, name);
    let answer = (sites.declaration && js_declares_name(&text, name))
        || (sites.parameter && js_parameter_list_names(&text, name));
    ANSWERS.with(|memo| memo.borrow_mut().insert(&key, (Arc::downgrade(&lines), answer)));
    answer
}
