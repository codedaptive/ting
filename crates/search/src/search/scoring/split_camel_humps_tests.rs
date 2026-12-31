// codechi:test zut
//! `split_camel_humps`.

use super::split_camel_humps::split_camel_humps;

#[test]
fn spaces_every_ascii_lower_to_upper_boundary() {
    assert_eq!(split_camel_humps("getUserName"), "get User Name");
    assert_eq!(split_camel_humps("aBcD"), "a Bc D");
    assert_eq!(split_camel_humps("HTMLParser"), "HTMLParser");
    assert_eq!(split_camel_humps("éA zB"), "éA z B");
}
