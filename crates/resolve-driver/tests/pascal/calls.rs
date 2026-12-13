use super::*;

// Fork pascal-scope.ts:114-133: a procedure value is a pointer, but a statement needing arguments is not a call.
#[test]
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
    for (name, target) in
        [("{read@TfrmClaims}.SetNow", Some("TfrmClaims::SetNow")), ("{call@TfrmClaims}.SetCompact", None)]
    {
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
