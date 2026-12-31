// codechi:test rit
use super::resolve_swift_type_path_call::resolve_swift_type_path_call;
use super::swift_memo::SwiftMemo;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

const A: &str = "A.swift";
const SRC: &str = "enum API {
    enum PackageController {
        struct GetRoute {
            static func query() {}
        }
    }
}
@Reducer
enum Path {
    case detail(Int)
}
";

fn target(name: &str) -> Option<String> {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let r = uref(
        "f",
        name,
        EdgeKind::Calls.into(),
        "B.swift",
        Language::Swift,
        1,
    );
    resolve_swift_type_path_call(&r, &ctx, &memo).map(|f| f.target_node_id)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_member_of_the_type_the_path_names_whole_or_shortened() {
    let ctx = swift_project(&[(A, SRC)]);
    let query = node_at(&ctx, A, 4).id;
    assert_eq!(
        target("API.PackageController.GetRoute.query"),
        Some(query.clone())
    );
    assert_eq!(target("PackageController.GetRoute.query"), Some(query));
    assert_eq!(target("Web.PackageController.query"), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_reducer_enums_generated_state_names_its_case() {
    let ctx = swift_project(&[(A, SRC)]);
    assert_eq!(target("Path.State.detail"), Some(node_at(&ctx, A, 10).id));
}
