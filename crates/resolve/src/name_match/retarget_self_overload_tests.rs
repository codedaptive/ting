// codechi:test rit
//! `retarget_self_overload`: fork name-matcher.ts:32391-32442 and `overloadSetOf` :32595-32613, Kotlin and Scala.

use super::retarget_self_overload::retarget_self_overload;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

const KOTLIN: &str = "src/Owner.kt";
const KOTLIN_TEXT: &str = "class Owner {
    fun f(a: Int, b: Int = 0) = 0
    fun f(a: Int, b: Int, c: Int) = 0
    fun g(a: Int) = 0
    fun g(vararg xs: Int) = 0
    fun h(a: Int) = 0
    fun h(a: String) = 0
    fun h() = 0
    fun k(a: Int) = 0
}
class Other {
    fun k() = 0
}
fun calls() {
    f(1)
    f(1, 2, 3)
    g(1, 2, 3)
    h(1)
    h()
    k()
    val r = ::g
}
";
const SCALA: &str = "src/OptionParser.scala";
const SCALA_TEXT: &str = "class OptionParser {
  def help(name: String): Unit = ()
  def help(x: Char, name: String): Unit =
    help(name)
}
";

fn project() -> MemoryContext {
    let method = |id: &str, owner: &str, name: &str, file: &str, language: Language, line: u32| {
        node(id, NodeKind::Method, name, &format!("{owner}::{name}"), file, language, line)
    };
    let mut ctx = context_of(vec![
        method("f2", "Owner", "f", KOTLIN, Language::Kotlin, 2),
        method("f3", "Owner", "f", KOTLIN, Language::Kotlin, 3),
        method("g1", "Owner", "g", KOTLIN, Language::Kotlin, 4),
        method("g_vararg", "Owner", "g", KOTLIN, Language::Kotlin, 5),
        method("h_int", "Owner", "h", KOTLIN, Language::Kotlin, 6),
        method("h_string", "Owner", "h", KOTLIN, Language::Kotlin, 7),
        method("h0", "Owner", "h", KOTLIN, Language::Kotlin, 8),
        method("k1", "Owner", "k", KOTLIN, Language::Kotlin, 9),
        method("other_k0", "Other", "k", KOTLIN, Language::Kotlin, 12),
        node("calls", NodeKind::Function, "calls", "calls", KOTLIN, Language::Kotlin, 14),
        method("help1", "OptionParser", "help", SCALA, Language::Scala, 2),
        method("help2", "OptionParser", "help", SCALA, Language::Scala, 3),
    ]);
    ctx.add_file(KOTLIN, KOTLIN_TEXT);
    ctx.add_file(SCALA, SCALA_TEXT);
    ctx
}

#[test]
fn zut_retarget_self_overload() {
    let ctx = project();
    let calls: ReferenceKind = EdgeKind::Calls.into();
    let references: ReferenceKind = EdgeKind::References.into();
    let mut failures = Vec::new();
    for (row, language, kind, name, line, column, target, want) in [
        ("scala self call to the one-parameter overload", Language::Scala, calls, "help", 4, 4, "help2", "help1"),
        ("own arity fits, a default parameter optional", Language::Kotlin, calls, "f", 15, 4, "f2", "f2"),
        ("three arguments to the three-parameter overload", Language::Kotlin, calls, "f", 16, 4, "f2", "f3"),
        ("a vararg takes any count", Language::Kotlin, calls, "g", 17, 4, "g1", "g_vararg"),
        ("two siblings fit: kept", Language::Kotlin, calls, "h", 18, 4, "h0", "h0"),
        ("no arguments to the empty overload", Language::Kotlin, calls, "h", 19, 4, "h_int", "h0"),
        ("another owner's namesake is no overload", Language::Kotlin, calls, "k", 20, 4, "k1", "k1"),
        ("no argument list at the reference", Language::Kotlin, calls, "g", 21, 14, "g1", "g1"),
        ("a language not enabled", Language::Java, calls, "f", 16, 4, "f2", "f2"),
        ("not a call", Language::Kotlin, references, "f", 16, 4, "f2", "f2"),
    ] {
        let file = if language == Language::Scala { SCALA } else { KOTLIN };
        let mut r = uref("calls", name, kind, file, language, line);
        r.column = column;
        let found = ResolvedRef::new(&r, target, 0.9, ResolvedBy::ExactMatch);
        let got = retarget_self_overload(found, &r, &ctx).target_node_id;
        if got != want {
            failures.push(format!("{row}: got {got}, want {want}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
