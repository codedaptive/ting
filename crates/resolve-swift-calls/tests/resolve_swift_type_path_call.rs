mod support;
use resolve_swift_calls::resolve_swift_type_path_call;
use resolve_type_memo::SwiftMemo;
use support::node_at;
use support::swift_project;
use ::resolve_base_model::test_support::uref;
use ::shared_model::EdgeKind;
use ::shared_model::Language;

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
fn a_reducer_enums_generated_state_names_its_case() {
    let ctx = swift_project(&[(A, SRC)]);
    assert_eq!(target("Path.State.detail"), Some(node_at(&ctx, A, 10).id));
}
