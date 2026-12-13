use super::*;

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
fn zit_fluent_chain_through_used_unit() {
    let (ctx, refs) = pascal_project(&[("JOSE.Consumer.pas", CONSUMER), ("JWTDemo.Form.Consumer.pas", CALLER)]);
    let name = "{args@TfrmConsumer}.TJOSEConsumerBuilder.NewConsumer.SetClaimsClass.SetVerificationKey";
    assert_eq!(answer(&ctx, &refs, name), Some(("IJOSEConsumerBuilder::SetVerificationKey".into(), EdgeKind::Calls)));
}

// Fork pascal-scope.ts:77-135, 280-350; JWTDemo.Form.Consumer.pas:151.
#[test]
fn zit_class_function_as_receiver() {
    let (ctx, refs) = pascal_project(&[("JOSE.Consumer.pas", CONSUMER), ("JWTDemo.Form.Consumer.pas", CALLER)]);
    assert_eq!(
        answer(&ctx, &refs, "{recv@TfrmConsumer}.TJOSEConsumerBuilder.NewConsumer"),
        Some(("TJOSEConsumerBuilder::NewConsumer".into(), EdgeKind::Calls))
    );
}

// Fork pascal-scope.ts:77-135, 280-350; JWTDemo.Form.Consumer.pas:264.
#[test]
fn zit_constructor_on_class() {
    let jwt = "unit JOSE.Core.JWT; interface type TJWT = class constructor Create; end; implementation end.";
    let caller = "unit U; interface uses JOSE.Core.JWT; type TfrmConsumer = class procedure BuildJWT; end; implementation procedure TfrmConsumer.BuildJWT; var LJWT: TJWT; begin LJWT := TJWT.Create; end; end.";
    let (ctx, refs) = pascal_project(&[("JOSE.Core.JWT.pas", jwt), ("U.pas", caller)]);
    assert_eq!(
        answer(&ctx, &refs, "{read=:TJWT@TfrmConsumer}.TJWT.Create"),
        Some(("TJWT::Create".into(), EdgeKind::Calls))
    );
}
