//! Razor type references through the file's `@using` namespaces and the ASP.NET framework resolver over a real index.
//! The files on disk under a root, extracted into a temp-folder store and resolved by `resolve_store_references` over
//! a `StoreContext` (`support::store_index`), which detects the default frameworks from the indexed files.
//!
//! Each test is a `rit_`: it runs three crates' code for real: extract's `extract_file`, the store crate's real
//! database, and resolve's `resolve_store_references` over it.

use crate::support::store_index::store_index;
use ::shared_model::{EdgeKind, NodeKind};

/// A `Widget` in `Lib.Models` and one in `Lib.Other`, `Lib.Other`'s indexed first.
const WIDGETS: [(&str, &str); 2] = [
    ("Lib/Other/Widget.cs", "namespace Lib.Other\n{\n    public class Widget\n    {\n    }\n}\n"),
    ("Lib/Models/Widget.cs", "namespace Lib.Models\n{\n    public class Widget\n    {\n    }\n}\n"),
];

/// The `(file, kind)` of each node named or qualified `name` that an edge of `kind` out of `from` (a file) reaches, sorted
/// (also read by `csharp_project_usings`).
pub(crate) fn targets(files: &[(&str, &str)], from: &str, name: &str, kind: EdgeKind) -> Vec<(String, NodeKind)> {
    let index = store_index(files, false, 10_000);
    let node = |id: &str| index.nodes.iter().find(|n| n.id == id);
    let mut found: Vec<(String, NodeKind)> = index
        .edges
        .iter()
        .filter(|e| e.kind == kind && node(&e.source).is_some_and(|n| n.file_path == from))
        .filter_map(|e| node(&e.target).filter(|n| n.name == name || n.qualified_name == name).map(|n| (n.file_path.clone(), n.kind)))
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found.dedup();
    found
}

pub(crate) const CASES: &[crate::Case] = &[
    // Fork index.ts:1955-1963, :3909-3955: a Razor tag's name resolves through the file's own `@using`, and through the
    // `_Imports.razor` of a folder above it, to the one namespace that declares it.
    ("rit_a_razor_using_picks_the_namespace_of_a_shared_name", || {
        let mut files = WIDGETS.to_vec();
        files.extend([
            ("Pages/Index.razor", "@using Lib.Models\n\n<Widget />\n"),
            ("Pages/_Imports.razor", "@using Lib.Models\n"),
            ("Pages/Admin/List.razor", "<h1>List</h1>\n<Widget />\n"),
        ]);
        let models = vec![("Lib/Models/Widget.cs".to_string(), NodeKind::Class)];
        assert_eq!(targets(&files, "Pages/Index.razor", "Widget", EdgeKind::References), models, "own @using");
        assert_eq!(targets(&files, "Pages/Admin/List.razor", "Widget", EdgeKind::References), models, "folder _Imports.razor");
    }),
    // Fork frameworks/csharp.ts:20-138 (Blazored/Toast BlazoredToasts.razor:11): in an ASP.NET project a component tag
    // reaches the component's partial class in its `.razor.cs` file, not the `.razor` component node.
    ("rit_an_aspnet_component_tag_reaches_its_partial_class", || {
        let files = [
            ("App/App.csproj", "<Project Sdk=\"Microsoft.NET.Sdk.Web\">\n</Project>\n"),
            ("App/Program.cs", "var builder = WebApplication.CreateBuilder(args);\nvar app = builder.Build();\napp.Run();\n"),
            ("App/Components/Toast.razor", "<div class=\"toast\">@Message</div>\n"),
            ("App/Components/Toast.razor.cs", "namespace App.Components\n{\n    public partial class Toast\n    {\n        public string Message { get; set; }\n    }\n}\n"),
            ("App/Components/Toasts.razor", "<div>\n    <Toast />\n</div>\n"),
        ];
        assert_eq!(
            targets(&files, "App/Components/Toasts.razor", "Toast", EdgeKind::References),
            [("App/Components/Toast.razor.cs".to_string(), NodeKind::Class)]
        );
    }),
];
