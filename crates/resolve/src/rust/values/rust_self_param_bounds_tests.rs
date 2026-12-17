// codechi:test zit
use super::rust_self_param_bounds;
use crate::rust::scopes::read_rust_scopes;

#[test]
fn renamed_parameters_receive_where_bounds_by_position() {
    let source = "impl<U> Holder< U > where U: Store { fn read(&self) { here(); } }";
    let scopes = read_rust_scopes(source);
    let bounds = rust_self_param_bounds("T", &scopes, source.find("here()").unwrap(), "src/lib.rs");
    assert_eq!(bounds["T"].text, "Store");
    assert_eq!(bounds["T"].file, "src/lib.rs");
}

#[test]
fn a_nested_argument_is_not_an_impl_parameter() {
    let source = "impl<U: Store> Holder<Box<U>> { fn read(&self) { here(); } }";
    let scopes = read_rust_scopes(source);
    assert!(
        rust_self_param_bounds("T", &scopes, source.find("here()").unwrap(), "src/lib.rs")
            .is_empty()
    );
}
