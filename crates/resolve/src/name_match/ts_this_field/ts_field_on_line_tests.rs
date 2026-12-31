// codechi:test zit
use super::ts_field_line::TsFieldLine;
use super::ts_field_on_line::ts_field_on_line;
use super::ts_injector::TsInjector;

fn plain(type_name: &str) -> TsFieldLine {
    TsFieldLine { type_name: type_name.into(), value_type: false, array: false, via: None, injector: None, open: 0 }
}

fn type_of(line: &str, field: &str) -> Option<String> {
    ts_field_on_line(line, field).map(|read| read.type_name)
}

// Fork name-matcher.ts:30136-30141,30221-30237.
#[test]
fn zut_typed_field() {
    assert_eq!(ts_field_on_line("    next: Service;", "next"), Some(plain("Service")));
}
// Fork :30139,30221-30237.
#[test]
fn zut_constructed_field() {
    assert_eq!(ts_field_on_line("this.child = new Service();", "child"), Some(plain("Service")));
}
// Fork :30138,30221-30237.
#[test]
fn zut_optional_generic_field() {
    assert_eq!(type_of("private readonly mailer?: Mailer<T>", "mailer").as_deref(), Some("Mailer"));
}
// Fork :30138,30221-30237.
#[test]
fn zut_definite_field() {
    assert_eq!(type_of("mailer!: Mailer", "mailer").as_deref(), Some("Mailer"));
}
// Fork :30137,30150: the type of a value, its name captured.
#[test]
fn zut_typeof_is_value_type() {
    assert_eq!(
        ts_field_on_line("storage: typeof DraftHub", "storage"),
        Some(TsFieldLine { value_type: true, ..plain("DraftHub") })
    );
}
// Fork :30089,30150: `[]` after the type, past its type arguments, is an array.
#[test]
fn zut_array_suffix_marks_array() {
    assert!(ts_field_on_line("items: Item[];", "items").is_some_and(|read| read.array));
    assert!(ts_field_on_line("items: Box<Item<A>>[];", "items").is_some_and(|read| read.array));
    assert!(ts_field_on_line("items: Item;", "items").is_some_and(|read| !read.array));
}
// Fork :30140,30156,30163: a wrapper names its method, and its `(` is the first after the field.
#[test]
fn zut_wrapper_names_method_and_open() {
    assert_eq!(
        ts_field_on_line(" x = this._register(new Emitter())", "x"),
        Some(TsFieldLine { via: Some((None, "_register".into())), open: 19, ..plain("Emitter") })
    );
}
// Fork :30140,30156: a wrapper on a field names its holder.
#[test]
fn zut_wrapper_names_holder() {
    assert_eq!(
        ts_field_on_line("x = this._store.add(new Emitter());", "x"),
        Some(TsFieldLine { via: Some((Some("_store".into()), "add".into())), open: 19, ..plain("Emitter") })
    );
}
// Fork :30140,30157: a wrapper around a `createInstance` carries the injector.
#[test]
fn zut_wrapper_with_create_instance_is_injected() {
    assert_eq!(
        ts_field_on_line("x = this._register(this.svc.createInstance(Emitter));", "x"),
        Some(TsFieldLine { via: Some((None, "_register".into())), injector: Some(TsInjector::CreateInstance), open: 18, ..plain("Emitter") })
    );
}
// Fork :30141,30159,30163.
#[test]
fn zut_injector_is_injected() {
    assert_eq!(
        ts_field_on_line("http = inject(HttpClient)", "http"),
        Some(TsFieldLine { injector: Some(TsInjector::Inject), open: 13, ..plain("HttpClient") })
    );
}
// Fork :30141,30159: a bare `createInstance` on a receiver is that injector.
#[test]
fn zut_bare_create_instance_is_injected() {
    assert_eq!(
        ts_field_on_line("f = this._insta.createInstance(Filter);", "f"),
        Some(TsFieldLine { injector: Some(TsInjector::CreateInstance), open: 30, ..plain("Filter") })
    );
}
// Fork :30146-30147,30163: an injector's type argument is its type, and its `(` follows the type arguments.
#[test]
fn zut_injector_type_argument_is_type() {
    assert_eq!(
        ts_field_on_line("p = inject<Params>(DIALOG_DATA);", "p"),
        Some(TsFieldLine { injector: Some(TsInjector::Inject), open: 18, ..plain("Params") })
    );
}
// Fork :30125-30127,30223-30227 enforce whole field tokens.
#[test]
fn zut_larger_or_private_token_does_not_match() {
    assert!(ts_field_on_line("nextOne: Service", "next").is_none());
    assert!(ts_field_on_line("#next: Service", "next").is_none());
}
// Fork :30136-30141,30221-30237 do not accept method calls as declarations.
#[test]
fn zut_method_call_is_not_a_declaration() {
    assert!(ts_field_on_line("this.next.register();", "next").is_none());
}
// Fork :30229-30237 tries patterns before positions.
#[test]
fn zut_pattern_order_precedes_position_order() {
    assert_eq!(type_of("child = new A(); child: B", "child").as_deref(), Some("B"));
}
