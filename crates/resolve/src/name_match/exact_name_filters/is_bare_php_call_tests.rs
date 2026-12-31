// codechi:test rit
use crate::name_match::ExactNameMemo;
use super::is_bare_php_call::is_bare_php_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

fn bare_php(language: Language, kind: EdgeKind, line: &str, name: &str, column: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.php", line);
    let mut r = uref("caller", name, kind.into(), "main.php", language, 1);
    r.column = column;
    is_bare_php_call(&r, &ctx, &ExactNameMemo::default())
}

fn bare(line: &str, name: &str, column: u32) -> bool {
    bare_php(Language::Php, EdgeKind::Calls, line, name, column)
}

/// Fork name-matcher.ts:4527-4536: the name at the column (after an optional `\`), then a call opener.
#[test]
fn function_calls_written_bare() {
    assert!(bare("return redirect($url);", "redirect", 7));
    assert!(bare("\\view('books.show')", "view", 0));
    assert!(bare("'size' => filesize($zip)", "filesize", 10));
    assert!(bare("$x ? a : view()", "view", 9));
}

/// Fork name-matcher.ts:4529-4536: a call expression's column at its receiver, or `->`/`::` before the name.
#[test]
fn calls_through_a_receiver() {
    assert!(!bare("$this->redirect()", "redirect", 0));
    assert!(!bare("$this->redirect()", "redirect", 7));
    assert!(!bare("$obj?->view()", "view", 7));
    assert!(!bare("Foo::view()", "view", 5));
}

/// Fork name-matcher.ts:4530-4531: the name must open a call.
#[test]
fn names_not_followed_by_a_call() {
    assert!(!bare("redirect = 1", "redirect", 0));
    assert!(!bare("redirects()", "redirect", 0));
}

/// Fork name-matcher.ts:4523-4526: PHP `calls` references to a `\w+` name, on a line the file has.
#[test]
fn other_references() {
    assert!(!bare_php(Language::Javascript, EdgeKind::Calls, "redirect()", "redirect", 0));
    assert!(!bare_php(Language::Php, EdgeKind::References, "redirect()", "redirect", 0));
    assert!(!bare("Foo\\view()", "Foo\\view", 0));
    let ctx = MemoryContext::default();
    let r = uref("caller", "redirect", EdgeKind::Calls.into(), "absent.php", Language::Php, 1);
    assert!(!is_bare_php_call(&r, &ctx, &ExactNameMemo::default()));
}
