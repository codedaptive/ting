//! The `.csproj` branches of C#'s exact-name filter (bb3151c9) over a real index: the files on disk under a
//! root, extracted into a temp-folder store and resolved by `resolve_store_references` over a `StoreContext`
//! (`support::store_index`), whose project root is where the C# rules list `.csproj` and `.props` files. Two types
//! share a name in two namespaces; which one a bare name in `App` lands on is decided by the project files alone:
//! a project `<Using Include>`, `<ImplicitUsings>`, a `global using` kept to its own project, and a project
//! `<Using … Static="true">` for a bare static call. Also the C# `using X.Y;` rule of qualified-name matching: a
//! project namespace, or no edge.
//!
//! Each test is an integration test: it runs three crates' code for real: extract's `extract_file`, the store's real
//! database, and resolve's `resolve_store_references` over it.

use crate::razor_usings::targets;
use crate::support::store_index::store_index;
use ::shared_model::{EdgeKind, NodeKind};

/// A `Widget` in `Lib.Core` and one in `Lib.Other`.
const WIDGETS: [(&str, &str); 2] = [
    ("Lib/Core/Widget.cs", "namespace Lib.Core\n{\n    public class Widget\n    {\n    }\n}\n"),
    ("Lib/Other/Widget.cs", "namespace Lib.Other\n{\n    public class Widget\n    {\n    }\n}\n"),
];

/// A program at `path` in namespace `App` that makes a bare `Widget`.
fn program(path: &'static str) -> (&'static str, &'static str) {
    let text = "namespace App\n{\n    public class Program\n    {\n        public void Run()\n        {\n            var w = new Widget();\n        }\n    }\n}\n";
    (path, text)
}

/// The files of the `Widget` declarations the edges out of `from` (a file) reach, sorted.
fn widget_targets(files: &[(&str, &str)], from: &str) -> Vec<String> {
    let index = store_index(files, false, 10_000);
    let file_of = |id: &str| index.nodes.iter().find(|n| n.id == id).map(|n| n.file_path.clone());
    let mut found: Vec<String> = index
        .edges
        .iter()
        .filter(|e| file_of(&e.source).as_deref() == Some(from))
        .filter(|e| index.nodes.iter().any(|n| n.id == e.target && n.name == "Widget"))
        .filter_map(|e| file_of(&e.target))
        .collect();
    found.sort();
    found.dedup();
    found
}

fn with(extra: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
    let mut files = WIDGETS.to_vec();
    files.extend_from_slice(extra);
    files
}

/// The files of the `Format` members that `App/Program.cs`'s bare `Format()` call reaches, sorted.
fn format_targets(files: &[(&str, &str)]) -> Vec<String> {
    let index = store_index(files, false, 10_000);
    let node = |id: &str| index.nodes.iter().find(|n| n.id == id);
    let mut found: Vec<String> = index
        .edges
        .iter()
        .filter(|e| node(&e.source).is_some_and(|n| n.file_path == "App/Program.cs"))
        .filter_map(|e| node(&e.target).filter(|n| n.name == "Format").map(|n| n.file_path.clone()))
        .collect();
    found.sort();
    found.dedup();
    found
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_project_using_decides_which_namespace_a_bare_type_name_sees", || {
        let core = with(&[
            ("App.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <ItemGroup>\n    <Using Include=\"Lib.Core\" />\n  </ItemGroup>\n</Project>\n"),
            program("App/Program.cs"),
        ]);
        assert_eq!(widget_targets(&core, "App/Program.cs"), ["Lib/Core/Widget.cs"]);
        let other = with(&[
            ("App.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <ItemGroup>\n    <Using Include=\"Lib.Other\" />\n  </ItemGroup>\n</Project>\n"),
            program("App/Program.cs"),
        ]);
        assert_eq!(widget_targets(&other, "App/Program.cs"), ["Lib/Other/Widget.cs"]);
    }),
    ("rit_a_props_file_above_the_project_adds_its_using", || {
        let files = with(&[
            ("Directory.Build.props", "<Project>\n  <ItemGroup>\n    <Using Include=\"Lib.Other\" />\n  </ItemGroup>\n</Project>\n"),
            ("App/App.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\" />\n"),
            program("App/Program.cs"),
        ]);
        assert_eq!(widget_targets(&files, "App/Program.cs"), ["Lib/Other/Widget.cs"]);
        let without: Vec<_> = files.iter().copied().filter(|(path, _)| *path != "Directory.Build.props").collect();
        assert_ne!(widget_targets(&without, "App/Program.cs"), ["Lib/Other/Widget.cs"], "the .props file decided it");
    }),
    ("rit_implicit_usings_import_the_sdk_namespaces", || {
        let files = [
            ("Sys/Widget.cs", "namespace System.IO\n{\n    public class Widget\n    {\n    }\n}\n"),
            WIDGETS[1],
            ("App.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <ImplicitUsings>enable</ImplicitUsings>\n  </PropertyGroup>\n</Project>\n"),
            program("App/Program.cs"),
        ];
        assert_eq!(widget_targets(&files, "App/Program.cs"), ["Sys/Widget.cs"]);
        let off = files.map(|(path, text)| (path, if path == "App.csproj" { "<Project Sdk=\"Microsoft.NET.Sdk\" />\n" } else { text }));
        assert_ne!(widget_targets(&off, "App/Program.cs"), ["Sys/Widget.cs"], "ImplicitUsings decided it");
    }),
    ("rit_a_global_using_reaches_only_its_own_project", || {
        let files = with(&[
            ("A/A.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\" />\n"),
            ("A/Usings.cs", "global using Lib.Core;\n"),
            program("A/Program.cs"),
            ("B/B.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\" />\n"),
            ("B/Usings.cs", "global using Lib.Other;\n"),
            program("B/Program.cs"),
        ]);
        assert_eq!(widget_targets(&files, "A/Program.cs"), ["Lib/Core/Widget.cs"]);
        assert_eq!(widget_targets(&files, "B/Program.cs"), ["Lib/Other/Widget.cs"]);
    }),
    ("rit_a_project_static_using_brings_a_types_members_into_scope", || {
        let helpers = [
            ("Lib/Core/Text.cs", "namespace Lib.Core\n{\n    public static class Text\n    {\n        public static string Format() { return \"\"; }\n    }\n}\n"),
            ("Lib/Other/Words.cs", "namespace Lib.Other\n{\n    public static class Words\n    {\n        public static string Format() { return \"\"; }\n    }\n}\n"),
            ("App/Program.cs", "namespace App\n{\n    public class Program\n    {\n        public string Run()\n        {\n            return Format();\n        }\n    }\n}\n"),
        ];
        assert_ne!(format_targets(&helpers), ["Lib/Core/Text.cs"], "the static using decided it");
        let mut files = helpers.to_vec();
        files.push(("App/App.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <ItemGroup>\n    <Using Include=\"Lib.Core.Text\" Static=\"true\" />\n  </ItemGroup>\n</Project>\n"));
        assert_eq!(format_targets(&files), ["Lib/Core/Text.cs"]);
    }),
    // Fork name-matcher.ts:15261-15269 and index.ts:4412-4416: a C# `using` of a project namespace reaches a namespace
    // node; a `using` of a namespace the project does not declare has no edge.
    ("rit_a_csharp_using_reaches_a_namespace_or_nothing", || {
        let using = "using Lib.Core;\nusing System.Text;\n\nnamespace App\n{\n    public class A\n    {\n    }\n}\n";
        let files = [
            ("Lib/Core/Widget.cs", "namespace Lib.Core\n{\n    public class Widget\n    {\n    }\n}\n"),
            ("Lib/Core/Gadget.cs", "namespace Lib.Core\n{\n    public class Gadget\n    {\n    }\n}\n"),
            ("App/A.cs", using),
            ("App/B.cs", using),
        ];
        for from in ["App/A.cs", "App/B.cs"] {
            let core = targets(&files, from, "Lib.Core", EdgeKind::Imports);
            assert!(!core.is_empty() && core.iter().all(|(_, kind)| *kind == NodeKind::Namespace), "{from}: {core:?}");
            assert_eq!(targets(&files, from, "System.Text", EdgeKind::Imports), [], "{from}");
        }
    }),
];
