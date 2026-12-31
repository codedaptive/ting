// codechi:test zit
use super::RawStrings;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn puts_back_masked_units_and_keeps_blanks_made_over_them() {
    let src = units("F(R\"T(x)T\") y");
    let raw = RawStrings::mask(&src);
    let mut blanked = raw.masked.clone();
    blanked[12] = u16::from(b' ');
    let mut want = src.clone();
    want[12] = u16::from(b' ');
    assert_eq!(raw.restore(blanked), want);
    let mut whole = raw.masked.clone();
    for u in whole.iter_mut().take(10) {
        *u = u16::from(b' ');
    }
    assert_eq!(String::from_utf16_lossy(&raw.restore(whole)), format!("{}) y", " ".repeat(10)));
}

#[test]
fn an_unchanged_or_resized_text_gives_the_original() {
    let src = units("R\"(a)\" x");
    let raw = RawStrings::mask(&src);
    assert_eq!(raw.restore(raw.masked.clone()), src);
    assert_eq!(raw.restore(units("short")), src);
    let plain = RawStrings::mask(&units("no raw"));
    assert_eq!(plain.restore(units("anything")), units("anything"));
}
