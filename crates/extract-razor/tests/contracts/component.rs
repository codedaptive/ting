//! The extraction half of the fork's `extraction.test.ts` "Razor / Blazor markup extraction" (the rest of those
//! tests is resolution).

use extract_razor::extract_razor;
use ::shared_model::Language;
use ::shared_model::NodeKind;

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

mod scripts;

#[test]
fn a_rejected_block_warns_at_its_line_and_later_blocks_still_contribute() {
    let source = "<h1>x</h1>\n@{\n  <p>@Model.Name</p>\n}\n@code {\n  Item _i = new Item();\n}\n";
    let result = extract_razor("Page.razor", source);
    assert_eq!(result.errors.len(), 1);
    let warning = &result.errors[0];
    assert_eq!((warning.severity, warning.line), (shared_model::Severity::Warning, Some(2)));
    assert!(warning.message.starts_with("the kernel gave no result for a csharp code block: defer:"));
    assert!(result.unresolved_references.iter().any(|r| r.reference_name == "Item" && r.line == 6));
}

#[test]
fn an_unclosed_outer_block_does_not_hide_a_complete_inner_block() {
    let result = extract_razor("Page.razor", "@code { open\n@{ Item _i = new Item(); }");
    assert!(result.unresolved_references.iter().any(|r| r.reference_name == "Item" && r.line == 2));
}

#[test]
fn incomplete_script_controls_leave_earlier_calls_in_place() {
    for tail in ["@if (open", "@* open", "@if (a) { <text>hidden(); }"] {
        let source = format!("<script>live(); {tail}</script>");
        let refs = names("Page.razor", &source);
        assert!(refs.iter().any(|name| name == "live"), "{tail}: {refs:?}");
        assert!(!refs.iter().any(|name| name == "hidden"), "{tail}: {refs:?}");
    }
}
