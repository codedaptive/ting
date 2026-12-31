// codechi:test zit
use super::vb_member_at_tests::nested;
use super::vb_path_receiver;
use crate::vbnet::vb_test_support::reference;

// Fork vbnet-receivers.ts:1553-1561: the head, then each link through the one before; none once a link is unknown.
#[test]
fn zut_vb_path_receiver() {
    let ctx = nested();
    let r = reference("move", "x.y", "Caller.vb", 3);
    for (head, links, expected) in [
        ("Win32", vec![], Some("win32")),
        ("Win32", vec!["ShowWindowCommands"], Some("enum")),
        ("Win32", vec!["[ShowWindowCommands]"], Some("enum")),
        ("Win32", vec!["Nope"], None),
        ("Nope", vec!["ShowWindowCommands"], None),
    ] {
        let links: Vec<String> = links.into_iter().map(str::to_string).collect();
        let got = vb_path_receiver(head, &links, &r, &ctx);
        let owner = got.as_ref().and_then(|g| g.owners.first()).map(|o| o.id.as_str());
        assert_eq!(owner, expected, "{head}.{links:?}");
        assert!(got.is_none_or(|g| g.through_type), "{head}.{links:?}");
    }
}
