// codechi:test zit
use super::{parse_parenless, ParenlessMode, ParenlessRef};

#[test]
fn zut_parse_parenless() {
    use ParenlessMode::*;
    let rows: [(&str, Option<(ParenlessMode, Option<&str>, Option<&str>, &[&str])>); 10] = [
        ("{call}.SetNow", Some((Call, None, None, &["SetNow"]))),
        ("{read=Callback@TConsumer}.FProvider.Value", Some((Read, Some("Callback"), Some("TConsumer"), &["FProvider", "Value"]))),
        ("{ref=FOnGet}.Handler", Some((Ref, Some("FOnGet"), None, &["Handler"]))),
        ("{recv@TOuter::TInner}.GetList", Some((Recv, None, Some("TOuter::TInner"), &["GetList"]))),
        ("{args}.A.B.C", Some((Args, None, None, &["A", "B", "C"]))),
        ("{read=:TJWT@TfrmConsumer}.TJWT.Create", Some((Read, Some(":TJWT"), Some("TfrmConsumer"), &["TJWT", "Create"]))),
        ("SetNow", None),
        ("{jump}.SetNow", None),
        ("{call}", None),
        ("{call}.", None),
    ];
    for (name, expected) in rows {
        let expected = expected.map(|(mode, target, class, path)| ParenlessRef {
            mode,
            target: target.map(str::to_string),
            class: class.map(str::to_string),
            path: path.iter().map(|s| s.to_string()).collect(),
        });
        assert_eq!(parse_parenless(name), expected, "{name}");
    }
}
