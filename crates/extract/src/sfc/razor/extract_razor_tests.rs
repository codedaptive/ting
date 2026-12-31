// codechi:test rit
//! The extraction half of the fork's `extraction.test.ts` "Razor / Blazor markup extraction" (the rest of those
//! tests is resolution).

use super::extract_razor;
use ::shared::Language;
use ::shared::NodeKind;

fn names(path: &str, src: &str) -> Vec<String> {
    extract_razor(path, src)
        .unresolved_references
        .into_iter()
        .map(|r| r.reference_name)
        .collect()
}

#[test]
fn one_component_node_and_no_file_node() {
    let r = extract_razor(
        "Views/Login.cshtml",
        "@model LoginViewModel\n<div class=\"form\">\n  <input asp-for=\"Email\" />\n</div>\n",
    );
    let kinds: Vec<NodeKind> = r.nodes.iter().map(|n| n.kind).collect();
    assert_eq!(kinds, [NodeKind::Component]);
    let c = &r.nodes[0];
    assert_eq!(
        (c.name.as_str(), c.qualified_name.as_str(), c.language),
        ("Login", "Views/Login.cshtml::Login", Language::Razor)
    );
    assert_eq!((c.end_line, c.is_exported), (5, Some(true)));
    assert!(r.edges.is_empty());
    assert_eq!(
        names("Views/Login.cshtml", "@model LoginViewModel\n"),
        ["LoginViewModel"]
    );
}

#[test]
fn component_tags_in_razor_files_only() {
    assert_eq!(
        names("Index.razor", "<div>\n  <ToastComponent />\n</div>\n"),
        ["ToastComponent"]
    );
    assert_eq!(
        names("Index.RAZOR", "<ToastComponent />\n"),
        ["ToastComponent"]
    );
    assert!(names("Index.cshtml", "<div>\n  <ToastComponent />\n</div>\n").is_empty());
}

#[test]
fn code_block_references_come_last_and_are_the_component_s() {
    let r = extract_razor(
        "Pages/List.razor",
        "<h1>List</h1>\n@code {\n  private CatalogBrand _b = new CatalogBrand();\n}\n<Pager />\n",
    );
    let id = r.nodes[0].id.clone();
    assert_eq!(r.unresolved_references[0].reference_name, "Pager");
    assert!(r.unresolved_references[1..]
        .iter()
        .any(|x| x.reference_name == "CatalogBrand" && x.line == 3));
    assert!(r.unresolved_references.iter().all(|x| x.from_node_id == id));
}

#[test]
fn extract_razor_script_call_belongs_to_component() {
    let path = "Views/Order.cshtml";
    let r = extract_razor(path, "@model OrderViewModel\n<div>Order</div>\n<script>\n  import { showToast } from '../site.js';\n  function save() { showToast('saved'); }\n</script>\n");
    assert_eq!(r.nodes.len(), 1);
    assert_eq!(r.nodes[0].kind, NodeKind::Component);
    assert!(r
        .unresolved_references
        .iter()
        .any(|x| x.reference_name == "showToast"
            && x.reference_kind.as_str() == "calls"
            && x.line == 5
            && x.language == Some(Language::Javascript)
            && x.file_path.as_deref() == Some(path)
            && x.from_node_id == r.nodes[0].id));
}

#[test]
fn extract_razor_script_with_razor_expressions() {
    let src = [
        "@model CartModel",
        "<script asp-location=\"Footer\">",
        "    var id = @Model.Id;",
        "    var url = '@Url.Action(\"Add\", \"Cart\")';",
        "    var data = @Html.Raw(Json.Serialize(Model.Items));",
        "    @* displayNotice(\"a comment\"); *@",
        "    @if (Model.ShowNotice)",
        "    {",
        "        <text>",
        "        displayNotice(\"@T(\"Added\").Text\");",
        "        </text>",
        "    }",
        "    else",
        "    {",
        "        var hidden = Model.Compute();",
        "    }",
        "    $(function () { AjaxCart.add(url); });",
        "</script>",
    ]
    .join("\n");
    let r = extract_razor("Views/Cart.cshtml", &src);
    let js: Vec<_> = r
        .unresolved_references
        .iter()
        .filter(|x| x.language == Some(Language::Javascript))
        .collect();
    assert!(js.iter().any(|x| x.reference_name == "displayNotice"));
    assert!(js.iter().all(|x| !["Html", "Json", "Model", "Url.Action"]
        .iter()
        .any(|n| x.reference_name.contains(n))));
}

#[test]
fn extract_razor_skips_non_executable_and_own_script_names() {
    let src = [
        "<script type=\"text/html\" id=\"row\"><div onclick=\"fromTemplate()\"></div></script>",
        "<script type=\"application/json\">{ \"fromTemplate\": 1 }</script>",
        "<script src=\"~/js/fromSrc.js\"></script>",
        "@* <script>fromTemplate();</script> *@",
        "<script>",
        "  function ownName() { return 1; }",
        "  ownName();",
        "</script>",
        "<script>",
        "  ownName();",
        "</script>",
    ]
    .join("\n");
    let r = extract_razor("Views/Page.cshtml", &src);
    assert_eq!(r.nodes.len(), 1);
    assert_eq!(r.nodes[0].kind, NodeKind::Component);
    assert!(r
        .unresolved_references
        .iter()
        .all(|x| !["fromTemplate", "fromSrc", "ownName"].contains(&x.reference_name.as_str())));
}

#[test]
fn extract_razor_keeps_global_script_calls() {
    let r = extract_razor(
        "Views/Page.cshtml",
        "<script>\n  setLocation('/x');\n  onlyAdmin();\n</script>\n",
    );
    for name in ["setLocation", "onlyAdmin"] {
        assert!(
            r.unresolved_references
                .iter()
                .any(|x| x.reference_name == name && x.language == Some(Language::Javascript)),
            "{name}"
        );
    }
}

#[test]
fn extract_razor_typed_script_language() {
    let r = extract_razor("Views/Typed.cshtml", "<script lang=\"ts\">\n  import { typedHelper } from '../helper';\n  const n: number = typedHelper(1);\n</script>\n");
    assert!(r
        .unresolved_references
        .iter()
        .any(|x| x.reference_name == "typedHelper" && x.language == Some(Language::Typescript)));
}

#[test]
fn extract_razor_keeps_code_and_script_languages() {
    let r = extract_razor(
        "Views/Page.cshtml",
        "@{ var x = Compute(); }\n<script>\n  loadPage();\n</script>\n",
    );
    assert!(r
        .unresolved_references
        .iter()
        .any(|x| x.reference_name == "loadPage" && x.language == Some(Language::Javascript)));
    assert!(r
        .unresolved_references
        .iter()
        .any(|x| x.reference_name == "Compute" && x.language == Some(Language::Razor)));
}
