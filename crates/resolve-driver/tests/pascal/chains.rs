use super::*;

// Fork name-matcher.ts:21057; JOSE.Context.pas:86.
#[test]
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
    assert_eq!(
        answer(&ctx, &refs, "TJOSECompactSerialization.Split().CheckIsJWS"),
        Some(("TJOSECompactSerialization::CheckIsJWS".into(), EdgeKind::Calls))
    );
}

// Fork name-matcher.ts:21052-21053; JOSE.Consumer.pas:222-223.
#[test]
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
    assert_eq!(
        answer(&ctx, &refs, "TJOSEConsumer.Create().SetKey"),
        Some(("TJOSEConsumer::SetKey".into(), EdgeKind::Calls))
    );
}

// Fork pascal-scope.ts:31-34, 578; JOSE.Producer.pas:130-132.
#[test]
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
    assert_eq!(
        answer(&ctx, &refs, "{read=FJWT@TJOSEProducer}.:TJWT.Clone"),
        Some(("TJWT::Clone".into(), EdgeKind::Calls))
    );
}
