// codechi:test zit
use super::{directive_kind, Directive};

#[test]
fn tells_each_kind_apart() {
    assert_eq!(directive_kind("v-for"), Some(Directive::For));
    for slot in ["#default", "v-slot", "v-slot:item", "slot-scope", "scope"] {
        assert_eq!(directive_kind(slot), Some(Directive::Slot), "{slot}");
    }
    for on in ["@click", "v-on", "v-on:keyup.enter"] {
        assert_eq!(directive_kind(on), Some(Directive::On), "{on}");
    }
    for expr in [":to", ".prop", "v-bind", "v-if", "v-model", "v-my-dir", "v-pre", "v-slots"] {
        assert_eq!(directive_kind(expr), Some(Directive::Expr), "{expr}");
    }
}

#[test]
fn plain_html_attributes_are_none() {
    for plain in ["class", "data-x", "href", "slot"] {
        assert_eq!(directive_kind(plain), None, "{plain}");
    }
}
