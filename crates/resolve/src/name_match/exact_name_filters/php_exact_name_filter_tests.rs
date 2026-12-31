// codechi:test rit
//! The `$this`/`self`/`static`/`parent` PHP call filter on its own (fork `name-matcher.ts:14573,14605`, its
//! `phpSelfReceiver` and `isPhpMethodInScope`, `9177-9224`).

use super::php_exact_name_filter::php_exact_name_filter;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

const COMMAND: &str = "src/Command/AddUserCommand.php";

/// Symfony's `AddUserCommand`, whose parent `Command` is outside the repository, an unrelated class and a trait with a
/// `helper` each, and a function `helper`.
fn symfony() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        COMMAND,
        "<?php\nnamespace App\\Command;\nuse Symfony\\Component\\Console\\Command\\Command;\nclass AddUserCommand extends Command {\n    public function __construct() {\n        parent::__construct();\n        $this->helper();\n        self::helper();\n        $other->helper();\n    }\n    private function helper() {}\n}\n",
    );
    ctx.add_file("src/Other.php", "<?php\nnamespace App;\nclass Other {\n    function helper() {}\n}\n");
    ctx.add_file("src/Helps.php", "<?php\nnamespace App;\ntrait Helps {\n    function helper() {}\n}\n");
    ctx.add_file("src/helpers.php", "<?php\nfunction helper() {}\n");
    for n in [
        php(NodeKind::Class, "App\\Command::AddUserCommand", COMMAND, 4, 12),
        php(NodeKind::Method, "App\\Command::AddUserCommand::__construct", COMMAND, 5, 10),
        php(NodeKind::Method, "App\\Command::AddUserCommand::helper", COMMAND, 11, 11),
        php(NodeKind::Class, "App::Other", "src/Other.php", 3, 5),
        php(NodeKind::Method, "App::Other::helper", "src/Other.php", 4, 4),
        php(NodeKind::Trait, "App::Helps", "src/Helps.php", 3, 5),
        php(NodeKind::Method, "App::Helps::helper", "src/Helps.php", 4, 4),
        php(NodeKind::Function, "helper", "src/helpers.php", 2, 2),
    ] {
        ctx.add_node(n);
    }
    ctx
}

fn php(kind: NodeKind, qn: &str, file: &str, start: u32, end: u32) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(qn, kind, name, qn, file, Language::Php, start);
    n.end_line = end;
    n
}

fn call(name: &str, line: u32, language: Language) -> ::resolve_base::types::UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), COMMAND, language, line)
}

const SELF_KEPT: &[&str] =
    &["App\\Command::AddUserCommand::__construct", "App\\Command::AddUserCommand::helper", "App::Helps::helper"];

/// Each row: the call's name, its line, and the id of every candidate it keeps; `None` when no filter applies.
#[test]
fn keeps_only_methods_in_the_calls_scope() {
    let ctx = symfony();
    let candidates: Vec<Node> = [
        ("App\\Command::AddUserCommand::__construct", NodeKind::Method, COMMAND, 5, 10),
        ("App\\Command::AddUserCommand::helper", NodeKind::Method, COMMAND, 11, 11),
        ("App::Other::helper", NodeKind::Method, "src/Other.php", 4, 4),
        ("App::Helps::helper", NodeKind::Method, "src/Helps.php", 4, 4),
        ("helper", NodeKind::Function, "src/helpers.php", 2, 2),
    ]
    .into_iter()
    .map(|(qn, kind, file, start, end)| php(kind, qn, file, start, end))
    .collect();
    let rows: [(&str, u32, Language, Option<&[&str]>); 6] = [
        // `parent::__construct()` past a parent outside the repository: not the constructor it is written in.
        ("__construct", 6, Language::Php, Some(&[])),
        // `$this->helper()`: its class's own methods (the filter reads no names), and a trait's past the outside
        // parent; never another class's or a function.
        ("helper", 7, Language::Php, Some(SELF_KEPT)),
        ("helper", 8, Language::Php, Some(SELF_KEPT)),
        // A call through any other receiver gets no filter.
        ("helper", 9, Language::Php, None),
        ("__construct", 5, Language::Php, None),
        ("__construct", 6, Language::Java, None),
    ];
    for (name, line, language, expected) in rows {
        let r = call(name, line, language);
        let kept = php_exact_name_filter(&r, &ctx, &ExactNameMemo::default()).map(|admits| {
            candidates.iter().filter(|n| admits(n)).map(|n| n.id.clone()).collect::<Vec<_>>()
        });
        let expected = expected.map(|ids| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>());
        assert_eq!(kept, expected, "{name} at line {line} {language:?}");
    }
}
