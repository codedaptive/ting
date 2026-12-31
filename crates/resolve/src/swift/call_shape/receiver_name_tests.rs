// codechi:test zut
use super::receiver_name::receiver_name;

#[test]
fn arguments_and_subscripts_drop_and_the_path_stays() {
    assert_eq!(
        receiver_name("Command::new(\"x\").short_flag('f')."),
        "Command::new.short_flag"
    );
    assert_eq!(receiver_name("    axis.entries."), "axis.entries");
    assert_eq!(receiver_name("return items[0]."), "items");
    assert_eq!(receiver_name("x = arg!(a)."), "arg");
}

#[test]
fn a_parenthesized_composite_literal_names_its_type_and_an_unbalanced_one_nothing() {
    assert_eq!(receiver_name("(JSON{data})."), "JSON");
    assert_eq!(receiver_name("foo)."), "");
}
