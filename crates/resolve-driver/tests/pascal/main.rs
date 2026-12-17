//! Pascal source fixtures extracted through the production language route.

use ::shared_model::{EdgeKind, Language, ReferenceKind, UnresolvedReference};
use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use resolve_driver::ReferenceResolver;

fn pascal_project(files: &[(&str, &str)]) -> (MemoryContext, Vec<UnresolvedReference>) {
    let mut ctx = MemoryContext::default();
    let mut refs = Vec::new();
    for (path, content) in files {
        let found = ::extract_language::extract_language_source(path, content, Language::Pascal)
            .unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
        ctx.add_file(path, content);
        for node in found.nodes {
            ctx.add_node(node);
        }
        refs.extend(found.unresolved_references);
    }
    let supertypes: Vec<_> = refs
        .iter()
        .filter(|r| matches!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Extends | EdgeKind::Implements)))
        .cloned()
        .collect();
    let resolver = ReferenceResolver::new(&ctx);
    let done = resolver.resolve_all(&supertypes);
    for edge in resolver.create_edges(&done.resolved) {
        ctx.record_supertype(&edge.source, &edge.target);
    }
    for r in &done.unresolved {
        ctx.record_unresolved_supertype(&r.from_node_id, &r.reference_name);
    }
    (ctx, refs)
}

mod calls;
mod chains;
mod units;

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
fn zit_statement_call_and_case() {
    for (source, name) in [
        (CLAIMS.to_string(), "{call@TfrmClaims}.SetNow"),
        (CLAIMS.replace("  SetNow;", "  setnow;"), "{call@TfrmClaims}.setnow"),
    ] {
        let (ctx, refs) = pascal_project(&[("JWTDemo.Form.Claims.pas", &source)]);
        assert_eq!(answer(&ctx, &refs, name), Some(("TfrmClaims::SetNow".into(), EdgeKind::Calls)), "{name}");
    }
}

// Fork pascal-scope.ts:36-42, 91, 120-133.
#[test]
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
    assert_eq!(
        answer(&ctx, &refs, "{read@TfrmClaims}.GetCompact"),
        Some(("TfrmClaims::GetCompact".into(), EdgeKind::Calls))
    );
}

// Fork pascal-scope.ts:190-212; JOSE.Providers.TaurusTLS.pas bare SHA256 call.
#[test]
fn zit_call_does_not_resolve_to_enum_member() {
    let algorithms = "unit Algorithms; interface type THMACAlgorithm = (SHA256, SHA384, SHA512); implementation end.";
    let caller = "unit U; interface uses Algorithms; procedure Hash; implementation procedure Hash; begin SHA256(@A[0], Length(A), @H[0]); end; end.";
    let (ctx, refs) = pascal_project(&[("Algorithms.pas", algorithms), ("U.pas", caller)]);
    assert_eq!(answer(&ctx, &refs, "SHA256"), None);
}

// Fork pascal-scope.ts:190-212; common graph edge JWTDemo.Form.Claims.pas:122.
#[test]
fn zit_plain_call_guard() {
    let (ctx, refs) = pascal_project(&[("JWTDemo.Form.Claims.pas", CLAIMS)]);
    assert_eq!(answer(&ctx, &refs, "BuildJWT"), Some(("TfrmClaims::BuildJWT".into(), EdgeKind::Calls)));
}
