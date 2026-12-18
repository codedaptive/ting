// codechi:test rit
//! Pascal scope and form synthesis through extracted project references.

mod integration {
    use std::collections::BTreeSet;
    use crate::driver::ReferenceResolver;
    use crate::synthesis::{synth_passes, SynthesisGraph};
    use crate::test_support::pascal_project;
    use ::resolve_base::context::{MemoryContext, ResolutionContext};
    use ::resolve_base::types::UnresolvedRef;
    use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, UnresolvedReference};

    fn answer(ctx: &MemoryContext, refs: &[UnresolvedReference], name: &str) -> Option<(String, EdgeKind)> {
        let found = refs.iter().find(|r| r.reference_name == name);
        assert!(found.is_some(), "missing extracted reference {name}: {refs:?}");
        let r = UnresolvedRef::from_reference(found.unwrap(), ctx);
        ReferenceResolver::new(ctx).resolve_one(&r).map(|result| {
            let target = ctx.get_node_by_id(&result.target_node_id).unwrap();
            let edge = ReferenceResolver::new(ctx).create_edges(&[result]);
            (target.qualified_name, edge[0].kind)
        })
    }

    const CLAIMS: &str = r#"unit JWTDemo.Form.Claims;
interface
 type TfrmClaims = class
 private
   FCompact: TJOSEBytes;
   procedure SetNow;
   function BuildJWT(AClaimsClass: TJWTClaimsClass): TJOSEBytes;
   procedure FormCreate(Sender: TObject);
   procedure actBuildJWSExecute(Sender: TObject);
 public
   property Compact: TJOSEBytes read FCompact;
 end;
implementation
procedure TfrmClaims.FormCreate(Sender: TObject);
begin
  SetNow;
end;
procedure TfrmClaims.actBuildJWSExecute(Sender: TObject);
begin
  Compact := BuildJWT(TMyClaims);
end;
end.
"#;

    // Fork pascal-scope.ts:77-91, 120-133; JWTDemo.Form.Claims.pas:131.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_statement_call_and_case() {
        for (source, name) in [(CLAIMS.to_string(), "{call@TfrmClaims}.SetNow"),
            (CLAIMS.replace("  SetNow;", "  setnow;"), "{call@TfrmClaims}.setnow")] {
            let (ctx, refs) = pascal_project(&[("JWTDemo.Form.Claims.pas", &source)]);
            assert_eq!(answer(&ctx, &refs, name), Some(("TfrmClaims::SetNow".into(), EdgeKind::Calls)), "{name}");
        }
    }

    // Fork pascal-scope.ts:36-42, 91, 120-133.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_read_function() {
        let source = r#"unit U;
interface
 type TfrmClaims = class
   FCompact: TJOSEBytes;
   function GetCompact: Boolean;
   procedure Show;
   property Compact: TJOSEBytes read FCompact;
 end;
implementation
procedure TfrmClaims.Show;
begin
  if GetCompact then Show;
end;
end.
"#;
        let (ctx, refs) = pascal_project(&[("U.pas", source)]);
        assert_eq!(answer(&ctx, &refs, "{read@TfrmClaims}.GetCompact"),
            Some(("TfrmClaims::GetCompact".into(), EdgeKind::Calls)));
    }

    const CONSUMER: &str = r#"unit JOSE.Consumer;
interface
 type IJOSEConsumerBuilder = interface
   function SetClaimsClass(AClaimsClass: TJWTClaimsClass): IJOSEConsumerBuilder;
   function SetVerificationKey(const AKey: TJOSEBytes): IJOSEConsumerBuilder;
   function SetSkipVerificationKeyValidation: IJOSEConsumerBuilder;
 end;
 TJOSEConsumerBuilder = class
   class function NewConsumer: IJOSEConsumerBuilder;
 end;
implementation
end.
"#;
    const CALLER: &str = r#"unit JWTDemo.Form.Consumer;
interface
uses JOSE.Consumer;
type TfrmConsumer = class
 procedure actBuildJWTConsumerExecute(Sender: TObject);
 procedure BuildJWT;
end;
implementation
procedure TfrmConsumer.actBuildJWTConsumerExecute(Sender: TObject);
begin
 ProcessConsumer(TJOSEConsumerBuilder.NewConsumer
   .SetClaimsClass(TJWTClaims)
   .SetVerificationKey(edtConsumerSecret.Text)
   .SetSkipVerificationKeyValidation);
end;
procedure TfrmConsumer.BuildJWT;
begin
 LBuilder := TJOSEConsumerBuilder.NewConsumer;
end;
end.
"#;

    // Fork pascal-scope.ts:77-135, 280-350; JWTDemo.Form.Consumer.pas:151.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_fluent_chain_through_used_unit() {
        let (ctx, refs) = pascal_project(&[("JOSE.Consumer.pas", CONSUMER), ("JWTDemo.Form.Consumer.pas", CALLER)]);
        let name = "{args@TfrmConsumer}.TJOSEConsumerBuilder.NewConsumer.SetClaimsClass.SetVerificationKey";
        assert_eq!(answer(&ctx, &refs, name), Some(("IJOSEConsumerBuilder::SetVerificationKey".into(), EdgeKind::Calls)));
    }

    // Fork pascal-scope.ts:77-135, 280-350; JWTDemo.Form.Consumer.pas:151.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_class_function_as_receiver() {
        let (ctx, refs) = pascal_project(&[("JOSE.Consumer.pas", CONSUMER), ("JWTDemo.Form.Consumer.pas", CALLER)]);
        assert_eq!(answer(&ctx, &refs, "{recv@TfrmConsumer}.TJOSEConsumerBuilder.NewConsumer"),
            Some(("TJOSEConsumerBuilder::NewConsumer".into(), EdgeKind::Calls)));
    }

    // Fork pascal-scope.ts:77-135, 280-350; JWTDemo.Form.Consumer.pas:264.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_constructor_on_class() {
        let jwt = "unit JOSE.Core.JWT; interface type TJWT = class constructor Create; end; implementation end.";
        let caller = "unit U; interface uses JOSE.Core.JWT; type TfrmConsumer = class procedure BuildJWT; end; implementation procedure TfrmConsumer.BuildJWT; var LJWT: TJWT; begin LJWT := TJWT.Create; end; end.";
        let (ctx, refs) = pascal_project(&[("JOSE.Core.JWT.pas", jwt), ("U.pas", caller)]);
        assert_eq!(answer(&ctx, &refs, "{read=:TJWT@TfrmConsumer}.TJWT.Create"),
            Some(("TJWT::Create".into(), EdgeKind::Calls)));
    }

    // Fork name-matcher.ts:21057; JOSE.Context.pas:86.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_chain_on_declared_return_type() {
        let base = r#"unit JOSE.Core.Base;
interface
 type TJOSECompactSerialization = record
   class function Split(const ACompactToken: TJOSEBytes): TJOSECompactSerialization; static;
   procedure CheckIsJWS;
 end;
implementation
end.
"#;
        let context = r#"unit JOSE.Context;
interface
uses JOSE.Core.Base;
type TJOSEContext = class
  FCompactToken: TJOSEBytes;
  procedure FromCompactToken;
end;
implementation
procedure TJOSEContext.FromCompactToken;
begin
  TJOSECompactSerialization.Split(FCompactToken).CheckIsJWS;
end;
end.
"#;
        let (ctx, refs) = pascal_project(&[("JOSE.Core.Base.pas", base), ("JOSE.Context.pas", context)]);
        assert_eq!(answer(&ctx, &refs, "TJOSECompactSerialization.Split().CheckIsJWS"),
            Some(("TJOSECompactSerialization::CheckIsJWS".into(), EdgeKind::Calls)));
    }

    // Fork name-matcher.ts:21052-21053; JOSE.Consumer.pas:222-223.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_chain_on_constructor_factory() {
        let consumer = r#"unit JOSE.Consumer;
interface
 type TJOSEConsumer = class
   constructor Create(AClaimsClass: TJWTClaimsClass);
   function SetKey(const AKey: TJOSEBytes): TJOSEConsumer;
 end;
 TJOSEConsumerBuilder = class
   FClaimsClass: TJWTClaimsClass;
   FKey: TJOSEBytes;
   function Build: IJOSEConsumer;
 end;
implementation
function TJOSEConsumerBuilder.Build: IJOSEConsumer;
begin
  Result := TJOSEConsumer.Create(FClaimsClass).SetKey(FKey);
end;
end.
"#;
        let (ctx, refs) = pascal_project(&[("JOSE.Consumer.pas", consumer)]);
        assert_eq!(answer(&ctx, &refs, "TJOSEConsumer.Create().SetKey"),
            Some(("TJOSEConsumer::SetKey".into(), EdgeKind::Calls)));
    }

    // Fork pascal-scope.ts:31-34, 578; JOSE.Producer.pas:130-132.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_local_type_head_resolves_method() {
        let jwt = r#"unit JOSE.Core.JWT;
interface
 type TJWT = class
   function Clone: TJWT;
 end;
implementation
end.
"#;
        let producer = r#"unit JOSE.Producer;
interface
uses JOSE.Core.JWT;
type TJOSEProducer = class
 private
   FJWT: TJWT;
   constructor Create(AJWT: TJWT; AKeys: TKeyPair; AAlg: TJOSEAlgorithmId);
end;
implementation
constructor TJOSEProducer.Create(AJWT: TJWT; AKeys: TKeyPair; AAlg: TJOSEAlgorithmId);
begin
  FJWT := AJWT.Clone;
end;
end.
"#;
        let (ctx, refs) = pascal_project(&[("JOSE.Core.JWT.pas", jwt), ("JOSE.Producer.pas", producer)]);
        assert_eq!(answer(&ctx, &refs, "{read=FJWT@TJOSEProducer}.:TJWT.Clone"),
            Some(("TJWT::Clone".into(), EdgeKind::Calls)));
    }

    // Fork pascal-scope.ts:114-133: a procedure value is a pointer, but a statement needing arguments is not a call.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_procedure_value_and_argumentless_statement() {
        let source = r#"unit U;
interface
 type TfrmClaims = class
   procedure SetNow;
   procedure SetCompact(const Value: TJOSEBytes);
   procedure FormCreate(Sender: TObject);
 end;
implementation
procedure TfrmClaims.FormCreate(Sender: TObject);
begin
  if SetNow then FormCreate;
  SetCompact;
end;
end.
"#;
        let (ctx, refs) = pascal_project(&[("U.pas", source)]);
        for (name, target) in [("{read@TfrmClaims}.SetNow", Some("TfrmClaims::SetNow")),
            ("{call@TfrmClaims}.SetCompact", None)] {
            let found = refs.iter().find(|r| r.reference_name == name);
            assert!(found.is_some(), "missing extracted reference {name}: {refs:?}");
            let r = UnresolvedRef::from_reference(found.unwrap(), &ctx);
            let resolver = ReferenceResolver::new(&ctx);
            let result = resolver.resolve_one(&r);
            if let Some(target) = target {
                assert!(result.is_some(), "{name} should resolve to a method pointer");
                let result = result.unwrap();
                assert_eq!(ctx.get_node_by_id(&result.target_node_id).unwrap().qualified_name, target);
                assert_eq!(result.metadata.as_ref().and_then(|m| m.get("fnRef")).and_then(|v| v.as_bool()), Some(true));
                assert_eq!(resolver.create_edges(&[result])[0].kind, EdgeKind::References);
            } else {
                assert!(result.is_none(), "{name} needs arguments");
            }
        }
    }

    // Fork pascal-scope.ts:503-507: used units are searched last first.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_last_used_unit_wins() {
        let first = "unit First;\ninterface\nfunction SetNow: Boolean;\nimplementation\nend.";
        let last = "unit Last;\ninterface\nfunction SetNow: Boolean;\nimplementation\nend.";
        let caller = "unit U;\ninterface\nuses First, Last;\ntype TfrmClaims = class procedure FormCreate; end;\nimplementation\nprocedure TfrmClaims.FormCreate;\nbegin\n if SetNow then FormCreate;\nend;\nend.";
        let (ctx, refs) = pascal_project(&[("First.pas", first), ("Last.pas", last), ("U.pas", caller)]);
        let name = "{read@TfrmClaims}.SetNow";
        let found = refs.iter().find(|r| r.reference_name == name);
        assert!(found.is_some(), "missing extracted reference {name}: {refs:?}");
        let r = UnresolvedRef::from_reference(found.unwrap(), &ctx);
        let result = ReferenceResolver::new(&ctx).resolve_one(&r);
        assert!(result.is_some(), "expected a used-unit function");
        let result = result.unwrap();
        let target = ctx.get_node_by_id(&result.target_node_id).unwrap();
        assert_eq!(target.file_path, "Last.pas");
        assert_eq!(target.qualified_name, "SetNow");
        assert_eq!(ReferenceResolver::new(&ctx).create_edges(&[result])[0].kind, EdgeKind::Calls);
    }

    // Fork pascal-scope.ts:190-212; JOSE.Providers.TaurusTLS.pas bare SHA256 call.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_call_does_not_resolve_to_enum_member() {
        let algorithms = "unit Algorithms; interface type THMACAlgorithm = (SHA256, SHA384, SHA512); implementation end.";
        let caller = "unit U; interface uses Algorithms; procedure Hash; implementation procedure Hash; begin SHA256(@A[0], Length(A), @H[0]); end; end.";
        let (ctx, refs) = pascal_project(&[("Algorithms.pas", algorithms), ("U.pas", caller)]);
        assert_eq!(answer(&ctx, &refs, "SHA256"), None);
    }

    // Fork pascal-scope.ts:190-212; common graph edge JWTDemo.Form.Claims.pas:122.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_plain_call_guard() {
        let (ctx, refs) = pascal_project(&[("JWTDemo.Form.Claims.pas", CLAIMS)]);
        assert_eq!(answer(&ctx, &refs, "BuildJWT"), Some(("TfrmClaims::BuildJWT".into(), EdgeKind::Calls)));
    }

    struct Graph<'a>(&'a MemoryContext);
    impl SynthesisGraph for Graph<'_> {
        fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
            self.0.get_all_files().iter().flat_map(|p| self.0.get_nodes_in_file(p)).filter(|n| n.kind == kind).collect()
        }
        fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
        fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
        fn node_by_id(&self, id: &str) -> Option<Node> { self.0.get_node_by_id(id) }
        fn nodes_by_name(&self, name: &str) -> Vec<Node> { self.0.get_nodes_by_name(name) }
        fn file_languages(&self) -> BTreeSet<Language> { BTreeSet::from([Language::Pascal]) }
    }

    // Fork callback-synthesizer.ts:3666-3688, 5371.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_form_file_link() {
        let form = "object frmClaims: TfrmClaims\nend\n";
        let (ctx, _) = pascal_project(&[("Form1.pas", CLAIMS), ("Form1.dfm", form), ("Orphan.dfm", form)]);
        let pass = synth_passes().iter().find(|p| p.name == "pascalEdges");
        assert!(pass.is_some(), "pascalEdges must be registered");
        let edges = (pass.unwrap().run)(&Graph(&ctx), &ctx);
        let file = |path: &str| ctx.get_nodes_in_file(path).into_iter().find(|n| n.kind == NodeKind::File).unwrap();
        assert_eq!(edges.len(), 1);
        assert_eq!((&edges[0].source, &edges[0].target, edges[0].kind), (&file("Form1.pas").id, &file("Form1.dfm").id, EdgeKind::References));
        let metadata = edges[0].metadata.as_ref().unwrap();
        assert_eq!(metadata.get("synthesizedBy").and_then(|v| v.as_str()), Some("pascal-form"));
        assert_eq!(metadata.get("registeredAt").and_then(|v| v.as_str()), Some("Form1.pas"));
    }
}
