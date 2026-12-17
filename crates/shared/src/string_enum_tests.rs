// codechi:test zut
//! Tests of `string_enum!` on an enum of its own: the generated behaviour is the same for every enum that uses it.

use std::str::FromStr;

string_enum! {
    enum Colour {
        Red => "red",
        DarkBlue => "dark_blue",
    }
}

#[test]
fn all_is_in_declaration_order_and_text_round_trips() {
    assert_eq!(Colour::ALL, &[Colour::Red, Colour::DarkBlue]);
    for colour in Colour::ALL {
        assert_eq!(Colour::from_str(colour.as_str()), Ok(*colour));
        assert_eq!(colour.to_string(), colour.as_str());
    }
}

#[test]
fn an_unknown_text_is_an_error_naming_the_enum() {
    assert_eq!(
        Colour::from_str("green"),
        Err("unknown Colour: green".to_string())
    );
}

#[test]
fn serde_uses_the_text_form() {
    assert_eq!(
        serde_json::to_string(&Colour::DarkBlue).unwrap(),
        "\"dark_blue\""
    );
    assert_eq!(
        serde_json::from_str::<Colour>("\"red\"").unwrap(),
        Colour::Red
    );
    assert!(serde_json::from_str::<Colour>("\"green\"").is_err());
}
