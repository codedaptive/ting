// codechi:test rit
//! How a bare PHP method name was written at its call site (fork `name-matcher.ts:9177-9190`).

use super::php_self_receiver::php_self_receiver;
use super::php_self_via::PhpSelfVia;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

/// Each row: the call's line, the reference's name, language and kind, and how it was written.
#[test]
fn this_self_and_static_are_own_parent_is_parent() {
    let calls = EdgeKind::Calls;
    let rows = [
        ("$this->save();", "save", Language::Php, calls, Some(PhpSelfVia::SelfOwn)),
        ("$x = $this ?-> save ($a);", "save", Language::Php, calls, Some(PhpSelfVia::SelfOwn)),
        ("return self::make($x);", "make", Language::Php, calls, Some(PhpSelfVia::SelfOwn)),
        ("static :: make ();", "make", Language::Php, calls, Some(PhpSelfVia::SelfOwn)),
        ("parent::boot();", "boot", Language::Php, calls, Some(PhpSelfVia::Parent)),
        ("myparent::boot();", "boot", Language::Php, calls, None),
        ("$other->save();", "save", Language::Php, calls, None),
        ("$this->saveAll();", "save", Language::Php, calls, None),
        ("$this->a.b();", "a.b", Language::Php, calls, None),
        ("$this->save();", "save", Language::Python, calls, None),
        ("$this->save();", "save", Language::Php, EdgeKind::References, None),
    ];
    for (line, name, language, kind, expected) in rows {
        let r = uref("caller", name, kind.into(), "c.php", language, 2);
        assert_eq!(php_self_receiver(&r, line), expected, "{line} {name}");
    }
    let r = uref("caller", "save", calls.into(), "c.php", Language::Php, 2);
    assert_eq!(php_self_receiver(&r, ""), None);
}
