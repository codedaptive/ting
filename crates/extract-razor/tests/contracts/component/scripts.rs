use super::*;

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
