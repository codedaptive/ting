// codechi:test zit
//! The type parameters a Go method repeats in its receiver.

use super::collect_go_receiver::collect_go_receiver;
use super::declared_parameters::DeclaredParameters;

fn read(head: &str) -> Vec<String> {
    let mut names = DeclaredParameters::new();
    collect_go_receiver(head, &mut names);
    names.into_keys().collect()
}

#[test]
fn a_named_or_unnamed_generic_receiver() {
    assert_eq!(read("func (p *Pool[T]) Get() T {"), ["T"]);
    assert_eq!(read("func (LazyLoader[K, V]) Load() {"), ["K", "V"]);
    assert_eq!(read("  func ( p Box[E] ) Open()"), ["E"]);
}

#[test]
fn a_plain_receiver_or_a_function_declares_nothing() {
    assert!(read("func (p *Plain) Take() Item {").is_empty());
    assert!(read("func Map[K any](m map[K]int) {").is_empty());
}
