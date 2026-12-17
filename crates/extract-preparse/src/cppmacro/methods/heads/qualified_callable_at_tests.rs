// codechi:test rit
use super::qualified_callable_at;
use ::source_files::js::js_view;

fn callable(text: &str) -> Option<(Vec<String>, usize)> {
    let units: Vec<u16> = text.encode_utf16().collect();
    qualified_callable_at(&units, &js_view(&units), 0)
}

fn segs(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|p| p.to_string()).collect()
}

#[test]
fn reads_qualified_names_before_an_argument_list() {
    assert_eq!(callable("Descriptor::file() const"), Some((segs(&["Descriptor", "file"]), 16)));
    assert_eq!(callable("::internal::ExtensionSet::Has(int)"), Some((segs(&["internal", "ExtensionSet", "Has"]), 29)));
    assert_eq!(callable("Box<T>::get ()"), Some((segs(&["Box<T>", "get"]), 12)));
    assert_eq!(callable("Wire::Read<int, 1>(int* v)"), Some((segs(&["Wire", "Read<int, 1>"]), 18)));
    assert_eq!(callable("C :: ~C()"), Some((segs(&["C", "~C"]), 7)));
}

#[test]
fn reads_operators_whole() {
    assert_eq!(callable("Matrix::operator()(int i)"), Some((segs(&["Matrix", "operator()"]), 18)));
    assert_eq!(callable("Matrix::operator [ ] (int i)"), Some((segs(&["Matrix", "operator[]"]), 21)));
    assert_eq!(callable("S::operator<<(int)"), Some((segs(&["S", "operator<<"]), 13)));
    assert_eq!(callable("S::operator bool()"), Some((segs(&["S", "operatorbool"]), 16)));
}

#[test]
fn is_none_without_a_qualifier_or_an_argument_list() {
    for text in ["file()", "operator()()", "A::b;", "A::~B::c()", "A::<", "Box<T::get()"] {
        assert_eq!(callable(text), None, "{text}");
    }
}
