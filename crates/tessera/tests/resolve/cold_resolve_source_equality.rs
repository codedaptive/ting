// codechi:test zit
use crate::support::cold_index::cold_index_with_source;

const TYPESCRIPT: &[(&str, &str)] = &[
    ("src/main.ts", "import { helper, Base, Shape } from './util';\nexport class Child extends Base implements Shape {}\nexport function run() { helper(); missing(); }\n"),
    ("src/util.ts", "export function helper() { return 1; }\nexport class Base {}\nexport interface Shape {}\n"),
];

const RUST: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    ("src/lib.rs", "mod a;\n#[path = \"x/b.rs\"] mod b;\nuse crate::a::thing;\npub fn run() { thing(); b::other(); }\n"),
    ("src/a.rs", "pub fn thing() {}\n"),
    ("src/x/b.rs", "pub fn other() {}\n"),
];

const CSHARP: &[(&str, &str)] = &[
    ("Lib/Core/Widget.cs", "namespace Lib.Core\n{\n    public class Widget\n    {\n    }\n}\n"),
    ("Lib/Other/Widget.cs", "namespace Lib.Other\n{\n    public class Widget\n    {\n    }\n}\n"),
    ("App.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <ItemGroup>\n    <Using Include=\"Lib.Core\" />\n  </ItemGroup>\n</Project>\n"),
    ("App/Program.cs", "namespace App\n{\n    public class Program\n    {\n        public void Run()\n        {\n            var w = new Widget();\n        }\n    }\n}\n"),
];

const VBNET: &[(&str, &str)] = &[
    ("App/App.vbproj", "<Project />\n"),
    ("Tool/Tool.vbproj", "<Project />\n"),
    ("App/Easings.vb", "Public Module Easings\n    Public Function Linear(t As Double) As Double\n        Return t\n    End Function\nEnd Module\n"),
    ("Tool/Easings.vb", "Public Module Easings\n    Public Function Linear(t As Double) As Double\n        Return t\n    End Function\nEnd Module\n"),
    ("App/Center.vb", "Public Class Center\n    Public Sub Animate()\n        Dim f = AddressOf Easings.Linear\n    End Sub\nEnd Class\n"),
];

#[test]
fn resolution_through_a_memory_source_matches_disk() {
    let fixtures: &[(&str, &[(&str, &str)], &[&str])] = &[
        ("typescript", TYPESCRIPT, &[]),
        ("rust", RUST, &[]),
        ("csharp", CSHARP, &[]),
        ("vbnet", VBNET, &[]),
    ];
    for &(name, files, declared) in fixtures {
        for workers in [1, 4] {
            let batch = 10_000;
            let disk = cold_index_with_source(files, declared, workers, batch, None);
            let memory = cold_index_with_source(files, declared, workers, batch, Some(files));
            let empty = cold_index_with_source(files, declared, workers, batch, Some(&[]));
            assert!(
                disk.2 > 0,
                "{name}, workers={workers}: no resolved references"
            );
            assert_eq!(
                memory.0, disk.0,
                "{name}, workers={workers}: store snapshot"
            );
            assert_eq!(memory.1, disk.1, "{name}, workers={workers}: cold snapshot");
            assert_ne!(
                empty.0, disk.0,
                "{name}, workers={workers}: empty source must change resolution"
            );
        }
    }
}
