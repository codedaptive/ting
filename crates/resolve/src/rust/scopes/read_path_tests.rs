// codechi:test zut
use super::read_path::read_path;

#[test]
fn a_path_is_read_through_its_separators_and_turbofish() {
    assert_eq!(read_path("Commands :: Build(x)", 0), (vec!["Commands", "Build"], 17));
    assert_eq!(read_path("Foo::<T>::Bar {", 0), (vec!["Foo", "Bar"], 13));
    assert_eq!(read_path("x @ y", 0), (vec!["x"], 1));
    assert_eq!(read_path("(a)", 0), (vec![], 0));
}
