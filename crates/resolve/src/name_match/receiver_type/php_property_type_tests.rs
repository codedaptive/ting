// codechi:test rit
//! A PHP `$this->prop` receiver's type. Expected values from fork name-matcher.ts:23503-23521, :23713-23727,
//! :24281-24349.

use super::php_property_type::php_property_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

/// The property type `prop` has at the call `$this->prop->go();`, the class's lines being `before`, the call, `after`.
fn read(before: &str, after: &str) -> Option<String> {
    let source = format!("<?php\nclass A {{\n{before}    function run() {{\n        $this->prop->go();\n    }}\n{after}}}\n");
    let line = u32::try_from(source.lines().position(|l| l.contains("$this->prop->go")).unwrap() + 1).unwrap();
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.php", &source);
    let r = uref("run", "this->prop.go", EdgeKind::Calls.into(), "A.php", Language::Php, line);
    php_property_type("prop", &r, &ctx)
}

#[test]
fn zut_php_property_type() {
    let long = format!("    private Long $prop; // {}\n", "x".repeat(10_000));
    let rows: [(&str, &str, &str, Option<&str>); 11] = [
        ("promoted parameter below the call", "", "    public function __construct(private readonly Validator $prop) {}\n", Some("Validator")),
        ("nullable typed property above", "    protected ?\\App\\Repo $prop;\n", "", Some("\\App\\Repo")),
        ("pseudoconstructor assignment below", "", "    function __construct() {\n        $this->prop = new Bar();\n    }\n", Some("Bar")),
        ("nearest line above the call wins", "    private First $prop;\n    function init() { $this->prop = new Second(); }\n", "", Some("Second")),
        ("a plain parameter is no property", "    function other(Foo $prop) {}\n", "", None),
        ("a union type gives nothing", "    private Foo|Bar $prop;\n", "", None),
        ("assigned from a typed constructor parameter", "", "    function __construct(Repo $repo) { $this->prop = $repo; }\n", Some("Repo")),
        ("assigned from a multi-line parameter list", "", "    function __construct(\n        Repo $repo\n    ) {\n        $this->prop = $repo;\n    }\n", Some("Repo")),
        ("another method's variable never types it", "    function other(Wrong $repo) {}\n    function set($repo) {\n        $this->prop = $repo;\n    }\n", "", None),
        ("assigned from a constructed local", "    function set() {\n        $made = new Made();\n        $this->prop = $made;\n    }\n", "", Some("Made")),
        ("a line over 10,000 units is skipped", &long, "", None),
    ];
    for (label, before, after, expected) in rows {
        assert_eq!(read(before, after).as_deref(), expected, "{label}");
    }
}
