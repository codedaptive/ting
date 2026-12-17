// codechi:test zut
//! `Visibility` text forms.

use super::Visibility;

#[test]
fn the_four_modifiers_round_trip() {
    let texts: Vec<&str> = Visibility::ALL.iter().map(|v| v.as_str()).collect();
    assert_eq!(texts, ["public", "private", "protected", "internal"]);
    assert_eq!("internal".parse::<Visibility>(), Ok(Visibility::Internal));
}
