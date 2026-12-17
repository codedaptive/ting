//! Confidence table rows for Pascal, VB.NET and Swift resolution.

use super::{check, store_found, Row};

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_confidence_pascal_vbnet_swift", || {
        let rows: &[Row<'_>] = &[
            Row {
                method: "IM", case: "Pascal enclosing class member", value: 0.9,
                by: "instance-method", fork: "pascal-scope.ts:497", rust: "r/driver/pascal/declaration_in_scope.rs:13,38",
                files: &[("U.pas", "unit U;\ninterface\ntype TfrmClaims = class\n procedure SetNow;\n procedure FormCreate;\nend;\nimplementation\nprocedure TfrmClaims.FormCreate;\nbegin\n  SetNow;\nend;\nend.\n")],
                from: "U.pas", target: "TfrmClaims::SetNow", imports: false,
            },
            Row {
                method: "Import", case: "Pascal declaration from used unit", value: 0.85,
                by: "import", fork: "pascal-scope.ts:506", rust: "r/driver/pascal/declaration_in_scope.rs:15,46",
                files: &[("Last.pas", "unit Last;\ninterface\nfunction SetNow: Boolean;\nimplementation\nend."), ("U.pas", "unit U;\ninterface\nuses Last;\ntype TfrmClaims = class procedure FormCreate; end;\nimplementation\nprocedure TfrmClaims.FormCreate;\nbegin\n if SetNow then FormCreate;\nend;\nend.")],
                from: "U.pas", target: "SetNow", imports: false,
            },
            Row {
                method: "IM", case: "Pascal dotted path through class", value: 0.9,
                by: "instance-method", fork: "pascal-scope.ts:523", rust: "r/driver/pascal/member_through_path.rs:10,30",
                files: &[("JOSE.Consumer.pas", "unit JOSE.Consumer;\ninterface\ntype IJOSEConsumerBuilder = interface\n function SetClaimsClass(AClaimsClass: TJWTClaimsClass): IJOSEConsumerBuilder;\nend;\nTJOSEConsumerBuilder = class\n class function NewConsumer: IJOSEConsumerBuilder;\nend;\nimplementation\nend.\n"), ("U.pas", "unit U;\ninterface\nuses JOSE.Consumer;\ntype TfrmConsumer = class\n procedure BuildJWT;\nend;\nimplementation\nprocedure TfrmConsumer.BuildJWT;\nbegin\n ProcessConsumer(TJOSEConsumerBuilder.NewConsumer\n   .SetClaimsClass(TJWTClaims));\nend;\nend.\n")],
                from: "U.pas", target: "TJOSEConsumerBuilder::NewConsumer", imports: false,
            },
            Row {
                method: "IM", case: "VB.NET extension declared for receiver type", value: 0.85,
                by: "instance-method", fork: "vbnet-receivers.ts:1338", rust: "r/vbnet/call/vb_extension_for.rs:50",
                files: &[("Greeter.vb", "Public Class Greeter\nEnd Class\n"), ("Ext.vb", "Imports System.Runtime.CompilerServices\nPublic Module Ext\n    <Extension> Public Function Shout(s As Greeter) As String\n        Return \"hello\"\n    End Function\nEnd Module\n"), ("Caller.vb", "Public Class Caller\n    Public Sub Go(g As Greeter)\n        g.Shout()\n    End Sub\nEnd Class\n")],
                from: "Caller.vb", target: "Ext::Shout", imports: false,
            },
            Row {
                method: "IM", case: "VB.NET loose generic extension", value: 0.7,
                by: "instance-method", fork: "vbnet-receivers.ts:1342", rust: "r/vbnet/call/vb_extension_for.rs:56",
                files: &[("Widget.vb", "Public Class Widget\nEnd Class\n"), ("Ext.vb", "Imports System.Runtime.CompilerServices\nPublic Module Ext\n    <Extension> Public Function Polish(Of T)(x As T) As T\n        Return x\n    End Function\nEnd Module\n"), ("Caller.vb", "Public Class Caller\n    Public Sub Go(w As Widget)\n        w.Polish()\n    End Sub\nEnd Class\n")],
                from: "Caller.vb", target: "Ext::Polish", imports: false,
            },
            Row {
                method: "QN", case: "VB.NET shared typed call", value: 0.85,
                by: "qualified-name", fork: "vbnet-receivers.ts:1371", rust: "r/vbnet/call/match_vb_typed_call.rs:65",
                files: &[("Holder.vb", "Public Class Holder\n    Public Shared Sub Reset()\n    End Sub\nEnd Class\n"), ("Caller.vb", "Public Class Caller\n    Public Sub Go()\n        Holder.Reset()\n    End Sub\nEnd Class\n")],
                from: "Caller.vb", target: "Holder::Reset", imports: false,
            },
            Row {
                method: "IM", case: "VB.NET call on a value's own method", value: 0.9,
                by: "instance-method", fork: "vbnet-receivers.ts:1400", rust: "r/vbnet/call/vb_call_on_value.rs:25",
                files: &[("Holder.vb", "Public Class Holder\n    Public Sub Run()\n    End Sub\nEnd Class\n"), ("Caller.vb", "Public Class Caller\n    Public Sub Go(h As Holder)\n        h.Run()\n    End Sub\nEnd Class\n")],
                from: "Caller.vb", target: "Holder::Run", imports: false,
            },
            Row {
                method: "IM", case: "VB.NET read through a typed value", value: 0.9,
                by: "instance-method", fork: "vbnet-receivers.ts:1741", rust: "r/vbnet/match_vb_member_read.rs:124",
                files: &[("Holder.vb", "Public Class Holder\n    Public Property Size As Integer\nEnd Class\n"), ("Caller.vb", "Public Class Caller\n    Public Sub Go(h As Holder)\n        Dim n = h.Size\n    End Sub\nEnd Class\n")],
                from: "Caller.vb", target: "Holder::Size", imports: false,
            },
            Row {
                method: "QN", case: "VB.NET type reached through namespace", value: 0.9,
                by: "qualified-name", fork: "vbnet-receivers.ts:1762", rust: "r/vbnet/match_vb_member_read.rs:116",
                files: &[("Acme/Acme.vbproj", "<Project><PropertyGroup><RootNamespace>Acme</RootNamespace></PropertyGroup></Project>\n"), ("Acme/Billing/Invoice.vb", "Namespace Billing\n    Public Class Invoice\n        Public Const MaxLines As Integer = 5\n    End Class\nEnd Namespace\n"), ("Acme/Main.vb", "Public Class Main\n    Public Sub Run()\n        Dim n = Billing.Invoice.MaxLines\n    End Sub\nEnd Class\n")],
                from: "Acme/Main.vb", target: "Billing::Invoice", imports: false,
            },
            Row {
                method: "QN", case: "VB.NET member reached through namespace and type", value: 0.9,
                by: "qualified-name", fork: "vbnet-receivers.ts:1803", rust: "r/vbnet/match_vb_member_read.rs:152",
                files: &[("Acme/Acme.vbproj", "<Project><PropertyGroup><RootNamespace>Acme</RootNamespace></PropertyGroup></Project>\n"), ("Acme/Billing/Invoice.vb", "Namespace Billing\n    Public Class Invoice\n        Public Const MaxLines As Integer = 5\n    End Class\nEnd Namespace\n"), ("Acme/Main.vb", "Public Class Main\n    Public Sub Run()\n        Dim n = Billing.Invoice.MaxLines\n    End Sub\nEnd Class\n")],
                from: "Acme/Main.vb", target: "Billing::Invoice::MaxLines", imports: false,
            },
            Row {
                method: "QN", case: "Swift call through a type path", value: 0.9,
                by: "qualified-name", fork: "swift-type-visibility.ts:646", rust: "r/swift/type_visibility/resolve_swift_type_path_call.rs:105",
                files: &[("Sources/App/API.swift", "enum API {\n    enum PackageController {\n        enum GetRoute {\n            static func query(on db: Int) -> Int { db }\n        }\n    }\n}\n"), ("Sources/App/Health.swift", "enum Health {\n    static func one() -> Int { API.PackageController.GetRoute.query(on: 1) }\n}\n")],
                from: "Sources/App/Health.swift", target: "API::PackageController::GetRoute::query", imports: false,
            },
            Row {
                method: "QN", case: "Swift qualified supertype", value: 0.9,
                by: "qualified-name", fork: "swift-type-visibility.ts:664", rust: "r/swift/type_visibility/resolve_swift_qualified_supertype.rs:27",
                files: &[("Sources/App/Kit.swift", "enum Kit {\n    protocol Runner {}\n}\n"), ("Sources/App/Uses.swift", "class QC: Kit.Runner {}\n")],
                from: "Sources/App/Uses.swift", target: "Kit::Runner", imports: false,
            },
            Row {
                method: "QN", case: "Swift static type call", value: 0.9,
                by: "qualified-name", fork: "swift-type-visibility.ts:1183", rust: "r/swift/type_visibility/resolve_swift_type_call.rs:137",
                files: &[("Sources/App/Helper.swift", "struct Helper { static func help() -> Int { 1 } }\n"), ("Sources/App/Entry.swift", "enum Entry {\n    static func own() -> Int { Helper.help() }\n}\n")],
                from: "Sources/App/Entry.swift", target: "Helper::help", imports: false,
            },
            Row {
                method: "swift-external-member", case: "Swift unresolved type-member reference", value: 0.8,
                by: "swift-external-member", fork: "swift-type-visibility.ts:1368", rust: "r/swift/type_visibility/swift_unresolved_type_member_edges.rs:70",
                files: &[("Sources/Life/LifeTool.swift", "import ArgumentParser\nstruct LifeTool: ParsableCommand {}\n"), ("Sources/Life/Caller.swift", "enum Caller {\n    static func go() { LifeTool.external() }\n}\n")],
                from: "Sources/Life/Caller.swift", target: "LifeTool", imports: false,
            },
            Row {
                method: "QN", case: "VB.NET read through a type to a constant", value: 0.9,
                by: "qualified-name", fork: "vbnet-receivers.ts:1802", rust: "r/vbnet/match_vb_member_read.rs:150",
                files: &[("Win32.vb", "Public Class Win32\n    Public Const SWP_NOSIZE As UInteger = &H1\nEnd Class\n"), ("Caller.vb", "Public Class Caller\n    Public Sub Move()\n        Dim f = Win32.SWP_NOSIZE\n    End Sub\nEnd Class\n")],
                from: "Caller.vb", target: "Win32::SWP_NOSIZE", imports: false,
            },
            Row {
                method: "QN", case: "VB.NET read through a type to a method", value: 0.85,
                by: "qualified-name", fork: "vbnet-receivers.ts:1795", rust: "r/vbnet/match_vb_member_read.rs:145",
                files: &[("AppSession.vb", "Public Class AppSession\n    Public Shared Sub OnTick()\n    End Sub\nEnd Class\n"), ("Caller.vb", "Public Class Caller\n    Public Sub Move()\n        Dim handler As Action = AddressOf AppSession.OnTick\n    End Sub\nEnd Class\n")],
                from: "Caller.vb", target: "AppSession::OnTick", imports: false,
            },
            Row {
                method: "Exact", case: "Pascal nested routine in scope", value: 0.95,
                by: "exact-match", fork: "pascal-scope.ts:381", rust: "r/driver/pascal/nested_routine_in_scope.rs:10,36",
                files: &[("Test.pas", "unit Test;\ninterface\ntype\n  TFoo = class\n    procedure Bar;\n  end;\nimplementation\nprocedure TFoo.Bar;\n  procedure Inner;\n  begin\n  end;\nbegin\n  Inner;\nend;\nend.")],
                from: "Test.pas", target: "TFoo::Bar::Inner", imports: false,
            },
            Row {
                method: "Import", case: "Pascal dotted path through unit", value: 0.9,
                by: "import", fork: "pascal-scope.ts:523", rust: "r/driver/pascal/member_through_path.rs:10,30",
                files: &[("Utils.pas", "unit Utils;\ninterface\nfunction Helper: Boolean;\nimplementation\nend."), ("U.pas", "unit U;\ninterface\nuses Utils;\ntype TFoo = class procedure Bar; end;\nimplementation\nprocedure TFoo.Bar;\nbegin\n if Utils.Helper then Bar;\nend;\nend.")],
                from: "U.pas", target: "Helper", imports: false,
            },
            Row {
                method: "Exact", case: "Pascal own declaration", value: 0.9,
                by: "exact-match", fork: "pascal-scope.ts:501", rust: "r/driver/pascal/declaration_in_scope.rs:13,40",
                files: &[("U.pas", "unit U;\ninterface\nfunction SetNow: Boolean;\ntype TfrmClaims = class procedure FormCreate; end;\nimplementation\nprocedure TfrmClaims.FormCreate;\nbegin\n if SetNow then FormCreate;\nend;\nend.")],
                from: "U.pas", target: "SetNow", imports: false,
            },
            Row {
                method: "IM", case: "VB.NET member-read head", value: 0.9,
                by: "instance-method", fork: "vbnet-receivers.ts:1751", rust: "r/vbnet/match_vb_member_read.rs:100",
                files: &[("Caller.vb", "Public Class Caller\n    Public Property Unknown As Object\n    Public Sub Go()\n        Dim n = Unknown.Missing\n    End Sub\nEnd Class\n")],
                from: "Caller.vb", target: "Caller::Unknown", imports: false,
            },
            Row {
                method: "IM", case: "VB.NET indexed call on value", value: 0.9,
                by: "instance-method", fork: "vbnet-receivers.ts:1404", rust: "r/vbnet/call/vb_call_on_value.rs:31",
                files: &[("Holder.vb", "Public Class Holder\n    Public Property Items As List(Of Integer)\nEnd Class\n"), ("Caller.vb", "Public Class Caller\n    Public Sub Go(h As Holder)\n        Dim n = h.Items(0)\n    End Sub\nEnd Class\n")],
                from: "Caller.vb", target: "Holder::Items", imports: false,
            },
            Row {
                method: "QN", case: "VB.NET indexed shared member read", value: 0.85,
                by: "qualified-name", fork: "vbnet-receivers.ts:1375,1583", rust: "r/vbnet/call/match_vb_typed_call.rs:68; r/vbnet/read_through.rs:32",
                files: &[("Holder.vb", "Public Class Holder\n    Public Shared Items As List(Of Integer)\nEnd Class\n"), ("Caller.vb", "Public Class Caller\n    Public Sub Go()\n        Dim n = Holder.Items(0)\n    End Sub\nEnd Class\n")],
                from: "Caller.vb", target: "Holder::Items", imports: false,
            },
        ];
        check(rows, |row| {
            if row.case == "VB.NET indexed call on value" || row.case == "VB.NET indexed shared member read" {
                let index = crate::support::store_index::store_index(row.files, row.imports, 10_000);
                let node = |id: &str| index.nodes.iter().find(|n| n.id == id);
                for edge in &index.edges {
                    if node(&edge.source).is_some_and(|n| n.file_path == row.from)
                        && node(&edge.target).is_some_and(|n| n.qualified_name == row.target)
                        && edge.metadata.as_ref().and_then(|m| m.get("resolvedBy")).and_then(|v| v.as_str()) == Some(row.by)
                    {
                        assert_eq!(edge.kind, ::shared_model::EdgeKind::References, "{}", row.case);
                    }
                }
                return super::edges_to(&index, row.from, row.target);
            }
            if !row.from.ends_with(".pas") {
                return store_found(row);
            }
    use ::resolve_driver::ReferenceResolver;
            use resolve_context_memory::MemoryContext;
            use resolve_base_model::context::ResolutionContext;
            use ::resolve_base_model::types::UnresolvedRef;
            use ::shared_model::Language;

            let mut ctx = MemoryContext::default();
            let mut refs = Vec::new();
            for (file, text) in row.files {
                ctx.add_file(file, text);
                let extracted = ::extract_language::extract_language_source(file, text, Language::Pascal)
                    .expect("extract Pascal fixture");
                for node in extracted.nodes {
                    ctx.add_node(node);
                }
                refs.extend(extracted.unresolved_references);
            }
            let name = match row.case {
                "Pascal enclosing class member" => "{call@TfrmClaims}.SetNow",
                "Pascal nested routine in scope" => "{call@TFoo}.Inner",
                "Pascal dotted path through unit" => "{read@TFoo}.Utils.Helper",
                "Pascal declaration from used unit" | "Pascal own declaration" => "{read@TfrmClaims}.SetNow",
                "Pascal dotted path through class" => {
                    "{recv@TfrmConsumer}.TJOSEConsumerBuilder.NewConsumer"
                }
                _ => unreachable!(),
            };
            let Some(reference) = refs.iter().find(|r| r.reference_name == name) else {
                return vec![];
            };
            let resolver = ReferenceResolver::new(&ctx);
            let Some(found) = resolver.resolve_one(&UnresolvedRef::from_reference(reference, &ctx))
            else {
                return vec![];
            };
            resolver
                .create_edges(&[found])
                .into_iter()
                .filter(|edge| {
                    ctx.get_node_by_id(&edge.target)
                        .is_some_and(|n| n.qualified_name == row.target)
                })
                .filter_map(|edge| {
                    let metadata = edge.metadata?;
                    Some((
                        metadata.get("confidence")?.as_f64()?,
                        metadata.get("resolvedBy")?.as_str()?.to_owned(),
                    ))
                })
                .collect()
        });
    }),
];
