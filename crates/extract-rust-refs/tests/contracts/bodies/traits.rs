use super::assert_names;

#[test]
fn reads_fn_names_by_path() {
    for (source, expected) in [
        ("m!(Fn(u8); FnMut(u8); FnOnce(u8));", &[][..]),
        ("m!(custom::Fn())", &["custom::Fn"]),
        ("m!(let x: Fn(u8) = h();)", &["h"]),
        ("m!(S { x: Fn(u8), y: h() })", &["h"]),
        ("m!(&Fn(u8); h())", &["h"]),
        ("m!(a < b, Fn(x), h())", &["h"]),
        ("m!(fn g<T: Fn(u8) + Send + FnMut()>(t: T) { h() })", &["h"]),
        ("m!(let b: Box<dyn for<'a> Fn(&'a u8)> = h();)", &["h"]),
        (
            "m!(fn g<F>(f: F) where F: for<'a> Fn(&'a u8) { h() })",
            &["h"],
        ),
        ("m!(fn g(f: impl for<'a> Fn(&'a u8)) { h() })", &["h"]),
        (
            "m!(fn g<F>(f: F) where F: Fn(u8) -> (u8, u8) + FnOnce() { h() })",
            &["h"],
        ),
        (
            "m!(fn g<F>(f: F) where F: Fn() -> [u8; 2] + FnOnce() { h() })",
            &["h"],
        ),
        (
            "m!(fn g<F>(f: F) where F: Fn() -> &u8 + FnOnce() { h() })",
            &["h"],
        ),
        (
            "m!(fn g<F>(f: F) where F: Fn() -> ! + FnOnce() { h() })",
            &["h"],
        ),
        ("m!(std::ops::Fn(u8); h())", &["h"]),
        ("m!(core::ops::FnMut(); h())", &["h"]),
        ("m!(::std::ops::FnOnce(); h())", &["h"]),
        ("m!(::core::ops::Fn(u8); h())", &["h"]),
        ("m!(S { f: custom::Fn(1) })", &["custom::Fn"]),
        ("m!(x + custom::Fn(1))", &["custom::Fn"]),
        ("m!(&custom::Fn(1))", &["custom::Fn"]),
        ("m!(fn g<T: Fn(u8)>(t: T) { h() })", &["h"]),
        ("m!(fn g<T>(t: T) where T: Clone + Fn(u8) { h() })", &["h"]),
        ("m!(let b: Box<dyn A + Fn(u8)> = k();)", &["k"]),
        ("m!(let r: &dyn Fn(u8) = &k;)", &[]),
        (
            "m!(fn g<F>(f: F) where for<'a> F: Fn(&'a u8) { h() })",
            &["h"],
        ),
        ("m!(trait Tr: Fn(u8) { fn m(&self) { h() } })", &["h"]),
        ("m!(S { a: x < y, f: custom::Fn(1) })", &["custom::Fn"]),
        ("m!(fn f(x: impl Iterator<Item: Fn(u8)>) { h() })", &["h"]),
        (
            "m!(fn g<F>(f: F) where F: Fn(u8) + FnOnce(u8) { h() })",
            &["h"],
        ),
        ("m!(x + f(a) + custom::Fn(1))", &["f", "custom::Fn"]),
    ] {
        assert_names(source, expected);
    }
}
