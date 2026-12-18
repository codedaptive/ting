// codechi:test rit
//! Pascal constructor filtering and scoped calls through extracted references.

mod integration {
    use crate::driver::ReferenceResolver;
    use crate::test_support::pascal_project;
    use ::resolve_base::context::{MemoryContext, ResolutionContext};
    use ::resolve_base::types::UnresolvedRef;
    use ::shared::{EdgeKind, UnresolvedReference};

    fn answer(ctx: &MemoryContext, refs: &[UnresolvedReference], name: &str, line: u32) -> Option<(String, EdgeKind)> {
        let found = refs.iter().find(|r| r.reference_name == name && r.line == line);
        assert!(found.is_some(), "missing extracted reference {name} at {line}: {refs:?}");
        let r = UnresolvedRef::from_reference(found.unwrap(), ctx);
        ReferenceResolver::new(ctx).resolve_one(&r).map(|result| {
            let target = ctx.get_node_by_id(&result.target_node_id).unwrap();
            let edge = ReferenceResolver::new(ctx).create_edges(&[result]);
            (target.qualified_name, edge[0].kind)
        })
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_resolve_one_pascal_create() {
        let cases = [
            // JOSE.Core.JWT.pas:186; fork index.ts:192-210, 3852-3862.
            ("self Create", r#"unit U;
interface
type TJWT = class
  constructor Create; overload;
  constructor Create(AHeader: TJWTHeaderClass; AClaims: TJWTClaimsClass); overload;
  constructor Create(AHeader: TJWTHeader; AClaims: TJWTClaims; AOwns: Boolean); overload;
end;
implementation
constructor TJWT.Create;
begin
  Create(TJWTHeader, TJWTClaims);
end;
constructor TJWT.Create(AHeader: TJWTHeader; AClaims: TJWTClaims; AOwns: Boolean);
begin
end;
end.
"#, "Create", 11, None),
            // JOSE.Core.JWK.pas:1390, trimmed: another class's Create is in the name pool, as TJWK's is in the
            // sample; fork index.ts:192-210, 3852-3862.
            ("generic receiver", r#"unit U;
interface
type TJSONWebKeySet = class
  FKeys: TObjectList<TJSONWebKey>;
  constructor Create;
end;
TOther = class
  constructor Create;
end;
implementation
constructor TJSONWebKeySet.Create;
begin
  inherited Create;
  FKeys := TObjectList<TJSONWebKey>.Create(True);
end;
end.
"#, "Create", 14, None),
            // Qualified TDefaultRSAProvider.Create call; fork index.ts:3852-3862, name-matcher.ts:25157-25164
            // (Strategy 1, opened at :25107).
            ("qualified Create", r#"unit U;
interface
type TDefaultRSAProvider = class
  constructor Create;
end;
procedure Build;
implementation
procedure Build;
begin
  TDefaultRSAProvider.Create;
end;
end.
"#, "TDefaultRSAProvider.Create", 10, Some("TDefaultRSAProvider::Create")),
            // Scoped Delete(0) call; fork pascal-scope.ts:138-171.
            ("scoped Delete", r#"unit U;
interface
type TKeyList = class
  procedure Delete(Index: Integer);
  procedure Clear;
end;
implementation
procedure TKeyList.Clear;
begin
  Delete(0);
end;
end.
"#, "Delete", 10, Some("TKeyList::Delete")),
        ];
        for (label, source, name, line, expected) in cases {
            let (ctx, refs) = pascal_project(&[("U.pas", source)]);
            assert_eq!(answer(&ctx, &refs, name, line), expected.map(|target| (target.into(), EdgeKind::Calls)), "{label}");
        }
    }
}
