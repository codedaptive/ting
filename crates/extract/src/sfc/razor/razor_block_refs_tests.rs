// codechi:test rit
use super::razor_block_refs;
use ::shared::Language;

fn refs(src: &str) -> Vec<(String, String, u32)> {
    let units: Vec<u16> = src.encode_utf16().collect();
    razor_block_refs("List.razor", &units, "component:c")
        .unresolved_references
        .into_iter()
        .inspect(|r| {
            assert_eq!(r.from_node_id, "component:c");
            assert_eq!((r.file_path.as_deref(), r.language), (Some("List.razor"), Some(Language::Razor)));
        })
        .map(|r| (r.reference_name, r.reference_kind.as_str().to_string(), r.line))
        .collect()
}

/// The fork's "delegates Blazor @code block C# to cover types used in component logic".
#[test]
fn a_code_block_s_type_uses_are_the_component_s_at_their_file_lines() {
    let got = refs("<h1>Catalog</h1>\n\n@code {\n  private CatalogService _svc = new CatalogService();\n  void Refresh() { _svc.Load(); }\n}\n");
    assert!(got.iter().any(|(name, _, line)| name == "CatalogService" && *line == 4), "{got:?}");
    assert!(got.iter().any(|(name, kind, line)| name.ends_with("Load") && kind == "calls" && *line == 5), "{got:?}");
}

#[test]
fn a_blank_block_gives_nothing() {
    assert!(refs("@code {\n  \n}\n@{ }").is_empty());
}

#[test]
fn a_block_the_kernel_declines_gives_a_warning_at_its_line_and_no_references() {
    let units: Vec<u16> = "<h1>x</h1>\n@{\n  <p>@Model.Name</p>\n}\n@code {\n  Item _i = new Item();\n}\n".encode_utf16().collect();
    let result = razor_block_refs("Page.razor", &units, "component:c");
    assert_eq!(result.errors.len(), 1);
    let warning = &result.errors[0];
    assert_eq!((warning.severity, warning.line), (::shared::Severity::Warning, Some(2)));
    assert!(warning.message.starts_with("the kernel gave no result for a csharp code block: defer:"), "{}", warning.message);
    assert!(result.unresolved_references.iter().all(|r| r.line >= 6), "only the @code block's references");
    assert!(result.unresolved_references.iter().any(|r| r.reference_name == "Item"));
}
