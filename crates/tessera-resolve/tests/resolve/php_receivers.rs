//! PHP call resolution over source files and hand-made extractor-shaped nodes and references.

use ::resolve_driver::ReferenceResolver;
use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

fn node(kind: NodeKind, qualified: &str, file: &str, start: u32, end: u32) -> Node {
    Node {
        id: format!("{}:{file}:{qualified}:{start}", kind.as_str()),
        kind,
        name: qualified.rsplit("::").next().unwrap().into(),
        qualified_name: qualified.into(),
        file_path: file.into(),
        language: Language::Php,
        start_line: start,
        end_line: end,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

const FILES: &[(&str, &str)] = &[
    ("controllers/UserController.php", r#"<?php
namespace App\Controller;
use App\Entity\User;
class UserController {
    public function save($n) {
        $user = new User();
        $user->setFullName($n);
    }
}
"#),
    ("controllers/PostController.php", r#"<?php
namespace App\Controller;
use App\Repository\PostRepository;
class PostController {
    public function index(PostRepository $posts) {
        $posts->findLatest();
    }
}
"#),
    ("controllers/AccountController.php", r#"<?php
namespace App\Controller;
use App\Utils\Validator;
class AccountController {
    public function __construct(private readonly Validator $validator) {}
    public function check($x) {
        $this->validator->validateUsername($x);
    }
}
"#),
    ("controllers/ChildController.php", r#"<?php
namespace App\Domain;
class ChildController {
    public function go() {
        $child = new Child();
        $child->inherited();
    }
}
"#),
    ("controllers/UnknownController.php", r#"<?php
namespace App\Controller;
class UnknownController {
    public function go() {
        $this->thing->run();
    }
}
"#),
    ("commands/AddUserCommand.php", r#"<?php
namespace App\Command;
use Symfony\Component\Console\Command\Command;
class AddUserCommand extends Command {
    public function __construct() {
        parent::__construct();
    }
}
"#),
    ("controllers/HelperController.php", r#"<?php
namespace App\Controller;
class HelperController {
    public function go() {
        $this->helper();
    }
    public function helper() {}
}
"#),
    ("controllers/EntryController.php", r#"<?php
namespace App\Controller;
use Dotenv\Parser\Entry;
class EntryController {
    public function go($entry) {
        $entry->getName();
    }
}
"#),
    ("entity/User.php", "<?php\nnamespace App\\Entity;\nclass User {\n    public function setFullName($n) {}\n}\n"),
    ("other/Person.php", r#"<?php
namespace App\Other;
class Person {
    public function setFullName($n) {}
    public function findLatest() {}
    public function run() {}
}
"#),
    ("repository/PostRepository.php", r#"<?php
namespace App\Repository;
class PostRepository {
    public function findLatest() {}
}
"#),
    ("utils/Validator.php", r#"<?php
namespace App\Utils;
class Validator {
    public function validateUsername($x) {}
}
"#),
    ("domain/Child.php", "<?php\nnamespace App\\Domain;\nclass Child extends Base {}\n"),
    ("domain/Base.php", "<?php\nnamespace App\\Domain;\nclass Base {\n    public function inherited() {}\n}\n"),
    ("parser/Entry.php", "<?php\nnamespace Dotenv\\Parser;\nclass Entry {\n    public function getName() {}\n}\n"),
];

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (file, text) in FILES {
        ctx.add_file(file, text);
    }
    for (file, class, start, end, methods) in [
        (
            "controllers/UserController.php",
            "App\\Controller::UserController",
            4,
            9,
            &[("save", 5, 8)][..],
        ),
        (
            "controllers/PostController.php",
            "App\\Controller::PostController",
            4,
            8,
            &[("index", 5, 7)][..],
        ),
        (
            "controllers/AccountController.php",
            "App\\Controller::AccountController",
            4,
            9,
            &[("__construct", 5, 5), ("check", 6, 8)][..],
        ),
        (
            "controllers/ChildController.php",
            "App\\Domain::ChildController",
            3,
            8,
            &[("go", 4, 7)][..],
        ),
        (
            "controllers/UnknownController.php",
            "App\\Controller::UnknownController",
            3,
            7,
            &[("go", 4, 6)][..],
        ),
        (
            "commands/AddUserCommand.php",
            "App\\Command::AddUserCommand",
            4,
            8,
            &[("__construct", 5, 7)][..],
        ),
        (
            "controllers/HelperController.php",
            "App\\Controller::HelperController",
            3,
            8,
            &[("go", 4, 6), ("helper", 7, 7)][..],
        ),
        (
            "controllers/EntryController.php",
            "App\\Controller::EntryController",
            4,
            8,
            &[("go", 5, 7)][..],
        ),
        (
            "entity/User.php",
            "App\\Entity::User",
            3,
            5,
            &[("setFullName", 4, 4)][..],
        ),
        (
            "other/Person.php",
            "App\\Other::Person",
            3,
            7,
            &[("setFullName", 4, 4), ("findLatest", 5, 5), ("run", 6, 6)][..],
        ),
        (
            "repository/PostRepository.php",
            "App\\Repository::PostRepository",
            3,
            5,
            &[("findLatest", 4, 4)][..],
        ),
        (
            "utils/Validator.php",
            "App\\Utils::Validator",
            3,
            5,
            &[("validateUsername", 4, 4)][..],
        ),
        ("domain/Child.php", "App\\Domain::Child", 3, 3, &[][..]),
        (
            "domain/Base.php",
            "App\\Domain::Base",
            3,
            5,
            &[("inherited", 4, 4)][..],
        ),
        (
            "parser/Entry.php",
            "Dotenv\\Parser::Entry",
            3,
            5,
            &[("getName", 4, 4)][..],
        ),
    ] {
        ctx.add_node(node(NodeKind::Class, class, file, start, end));
        for (name, start, end) in methods {
            ctx.add_node(node(
                NodeKind::Method,
                &format!("{class}::{name}"),
                file,
                *start,
                *end,
            ));
        }
    }
    let child = ctx
        .get_nodes_by_qualified_name("App\\Domain::Child")
        .remove(0);
    let base = ctx
        .get_nodes_by_qualified_name("App\\Domain::Base")
        .remove(0);
    ctx.record_supertype(&child.id, &base.id);
    ctx
}

struct Case {
    from: &'static str,
    reference: &'static str,
    line: u32,
    expected: Option<(&'static str, Option<f64>, Option<&'static str>)>,
    reject_self: bool,
}

const CASES: &[Case] = &[
    Case {
        from: "App\\Controller::UserController::save",
        reference: "user.setFullName",
        line: 7,
        expected: Some((
            "App\\Entity::User::setFullName",
            Some(0.9),
            Some("instance-method"),
        )),
        reject_self: false,
    },
    Case {
        from: "App\\Controller::PostController::index",
        reference: "posts.findLatest",
        line: 6,
        expected: Some((
            "App\\Repository::PostRepository::findLatest",
            Some(0.9),
            Some("instance-method"),
        )),
        reject_self: false,
    },
    Case {
        from: "App\\Controller::AccountController::check",
        reference: "this->validator.validateUsername",
        line: 7,
        expected: Some((
            "App\\Utils::Validator::validateUsername",
            Some(0.9),
            Some("instance-method"),
        )),
        reject_self: false,
    },
    Case {
        from: "App\\Domain::ChildController::go",
        reference: "child.inherited",
        line: 6,
        expected: Some((
            "App\\Domain::Base::inherited",
            Some(0.9),
            Some("instance-method"),
        )),
        reject_self: false,
    },
    Case {
        from: "App\\Controller::UnknownController::go",
        reference: "this->thing.run",
        line: 5,
        expected: None,
        reject_self: false,
    },
    Case {
        from: "App\\Command::AddUserCommand::__construct",
        reference: "__construct",
        line: 6,
        expected: None,
        reject_self: true,
    },
    Case {
        from: "App\\Controller::HelperController::go",
        reference: "helper",
        line: 5,
        expected: Some(("App\\Controller::HelperController::helper", None, None)),
        reject_self: false,
    },
    Case {
        from: "App\\Controller::EntryController::go",
        reference: "entry.getName",
        line: 6,
        expected: Some((
            "Dotenv\\Parser::Entry::getName",
            Some(0.8),
            Some("instance-method"),
        )),
        reject_self: false,
    },
];

fn check_case(case: &Case) {
    let ctx = project();
    let from = ctx.get_nodes_by_qualified_name(case.from).remove(0);
    let reference = UnresolvedRef {
        from_node_id: from.id.clone(),
        reference_name: case.reference.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: case.line,
        column: 0,
        file_path: from.file_path.clone(),
        language: Language::Php,
        candidates: None,
        row_id: None,
        name_tail: None,
    };
    let resolver = ReferenceResolver::new(&ctx);
    let resolved = resolver
        .resolve_one(&reference)
        .into_iter()
        .collect::<Vec<_>>();
    let edges = resolver.create_edges(&resolved);
    let calls: Vec<_> = edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Calls && edge.line == Some(case.line))
        .collect();
    if case.reject_self {
        assert!(
            calls.iter().all(|edge| edge.target != from.id),
            "parent call linked to itself: {calls:?}"
        );
    }
    match case.expected {
        None => assert!(calls.is_empty(), "unexpected calls: {calls:?}"),
        Some((target, confidence, strategy)) => {
            assert_eq!(calls.len(), 1, "expected one calls edge, got {calls:?}");
            assert_eq!(
                ctx.get_node_by_id(&calls[0].target).unwrap().qualified_name,
                target
            );
            if let Some(confidence) = confidence {
                assert_eq!(
                    calls[0]
                        .metadata
                        .as_ref()
                        .and_then(|m| m.get("confidence"))
                        .and_then(|v| v.as_f64()),
                    Some(confidence)
                );
            }
            if let Some(strategy) = strategy {
                assert_eq!(
                    calls[0]
                        .metadata
                        .as_ref()
                        .and_then(|m| m.get("resolvedBy"))
                        .and_then(|v| v.as_str()),
                    Some(strategy)
                );
            }
        }
    }
}

macro_rules! cases {
    ($($name:ident: $row:expr;)*) => {
        pub(crate) const ROWS: &[crate::Case] = &[
            $((stringify!($name), || { check_case(&CASES[$row]); }),)*
        ];
    };
}

cases! {
    typed_local: 0;
    typed_parameter: 1;
    promoted_property: 2;
    inherited_method: 3;
    untyped_property: 4;
    external_parent_constructor: 5;
    self_helper: 6;
    receiver_name_guess: 7;
}
