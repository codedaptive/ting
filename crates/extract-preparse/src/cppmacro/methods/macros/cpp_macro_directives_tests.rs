// codechi:test rit
use super::{cpp_code_scan, cpp_macro_directives};
use ::source_files::js::js_view;

fn read(text: &str) -> (Vec<(String, Vec<String>, String, usize)>, Vec<(String, usize)>) {
    let units: Vec<u16> = text.encode_utf16().collect();
    let (directives, _) = cpp_code_scan(&units, &js_view(&units), None);
    let (macros, undefs) = cpp_macro_directives(&units, &directives);
    let macros = macros.into_iter().map(|m| (m.name, m.params, String::from_utf16_lossy(&m.body), m.at)).collect();
    (macros, undefs)
}

#[test]
fn reads_function_like_defines_with_spliced_bodies() {
    let text = "#define ACC(CLASS, FIELD) \\\n  int CLASS::FIELD() /* x */ const {} // c\n#define OBJ 1\n#undef ACC\n";
    let (macros, undefs) = read(text);
    assert_eq!(macros, vec![("ACC".into(), vec!["CLASS".into(), "FIELD".into()], "    int CLASS::FIELD()   const {} ".into(), 0)]);
    assert_eq!(undefs, vec![("ACC".into(), 85)]);
}

#[test]
fn leaves_out_variadic_and_keeps_parameterless_macros() {
    let text = "#define V(a, ...) a\n# define  E( ) inline void E::f() {}\n";
    let (macros, _) = read(text);
    assert_eq!(macros.len(), 1);
    assert_eq!(macros[0].0, "E");
    assert!(macros[0].1.is_empty());
    assert_eq!(macros[0].2, " inline void E::f() {}");
}
