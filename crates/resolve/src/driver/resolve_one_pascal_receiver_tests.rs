// codechi:test rit
//! Pascal receiver resolution through extracted project references.

mod integration {
    use crate::driver::ReferenceResolver;
    use crate::test_support::pascal_project;
    use ::resolve_base::context::ResolutionContext;
    use ::resolve_base::types::{ResolvedBy, UnresolvedRef};

    const SIGNING: &str = r#"unit Signing;
interface
type
  TSigner = class
    procedure Sign(Value: Integer);
    class function Make(Value: Integer): TSigner;
  end;
  TKeySet = class
    procedure AddKey(Value: Integer);
  end;
  TSigningBase = class
    class function VerifyCertificate(const ACertificate: TBytes; AExpected: Integer): Boolean;
  end;
implementation
class function TSigningBase.VerifyCertificate(const ACertificate: TBytes; AExpected: Integer): Boolean;
begin
  Result := True;
end;
end.
"#;

    const ECDSA: &str = r#"unit ECDSA;
interface
uses Signing;
type TECDSA = class(TSigningBase)
end;
implementation
end.
"#;

    const LOCAL: &str = r#"unit MainForm;
interface
uses Signing;
type TfrmMain = class
  procedure Go;
end;
implementation
procedure TfrmMain.Go;
var LSigner: TSigner;
begin
  LSigner.Sign(1);
end;
end.
"#;

    const LIST: &str = r#"unit MainForm;
interface
uses Signing;
type TfrmMain = class
  procedure Go;
end;
implementation
procedure TfrmMain.Go;
var LA, LSet: TKeySet;
begin
  LSet.AddKey(1);
end;
end.
"#;

    const CLASS: &str = r#"unit MainForm;
interface
uses Signing;
type TfrmMain = class
  procedure Go;
end;
implementation
procedure TfrmMain.Go;
begin
  TSigner.Make(1);
end;
end.
"#;

    const INHERITED: &str = r#"unit MainForm;
interface
uses Signing, ECDSA;
type TfrmMain = class
  procedure Go;
end;
implementation
procedure TfrmMain.Go;
var LCert: TBytes;
begin
  if TECDSA.VerifyCertificate(LCert, 1) then
    Exit;
end;
end.
"#;

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_resolve_one_pascal_receivers() {
        let cases = [
            ("typed local", LOCAL, false, "LSigner.Sign", "TSigner::Sign", 0.9, ResolvedBy::InstanceMethod),
            ("typed name list", LIST, false, "LSet.AddKey", "TKeySet::AddKey", 0.9, ResolvedBy::InstanceMethod),
            ("class receiver", CLASS, false, "TSigner.Make", "TSigner::Make", 0.85, ResolvedBy::QualifiedName),
            ("inherited class receiver", INHERITED, true, "TECDSA.VerifyCertificate", "TSigningBase::VerifyCertificate", 0.85, ResolvedBy::QualifiedName),
        ];
        let mut failures = Vec::new();
        for (label, source, inherited, name, target, confidence, strategy) in cases {
            let mut files = vec![("Signing.pas", SIGNING), ("MainForm.pas", source)];
            if inherited {
                files.push(("ECDSA.pas", ECDSA));
            }
            let (ctx, refs) = pascal_project(&files);
            let Some(reference) = refs.iter().find(|r| r.reference_name == name) else {
                failures.push(format!("{label}: missing extracted reference {name}: {refs:?}"));
                continue;
            };
            let unresolved = UnresolvedRef::from_reference(reference, &ctx);
            let got = ReferenceResolver::new(&ctx).resolve_one(&unresolved).map(|result| {
                let node = ctx.get_node_by_id(&result.target_node_id).unwrap();
                (node.qualified_name, result.confidence, result.resolved_by)
            });
            let expected = Some((target.to_string(), confidence, strategy));
            if got != expected {
                failures.push(format!("{label}: got {got:?}, expected {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
