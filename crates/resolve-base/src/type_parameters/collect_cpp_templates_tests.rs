// codechi:test zit
//! The parameters of the `template <...>` head above a C++ declaration.

use super::collect_cpp_templates::collect_cpp_templates;
use super::declared_parameters::DeclaredParameters;

fn read(text: &str, start_line: u32) -> Vec<String> {
    let lines: Vec<String> = text.split('\n').map(String::from).collect();
    let mut names = DeclaredParameters::new();
    collect_cpp_templates(&lines, start_line, &mut names);
    names.into_keys().collect()
}

#[test]
fn the_head_on_the_lines_just_above() {
    assert_eq!(
        read("template <typename T, int N>\nclass Box {", 2),
        ["N", "T"]
    );
    assert_eq!(
        read("template <typename A>\ntemplate <class B>\nclass X {", 3),
        ["A", "B"]
    );
}

#[test]
fn a_head_more_than_two_lines_up_is_not_read() {
    assert!(read("template <typename T>\n\n\nclass Box {", 4).is_empty());
}

#[test]
fn no_template_head_reads_nothing_and_a_start_past_the_file_is_safe() {
    assert!(read("class Spec<Foo> {};", 1).is_empty());
    assert!(read("class A {};", 50).is_empty());
}
