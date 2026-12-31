// codechi:test zut
//! `cpp_declarator_type`: declarations and uses of a name on one line of C++ (fork name-matcher.ts:16586-16782).

use super::cpp_declarator_type::cpp_declarator_type;

#[test]
fn zut_cpp_declarator_type_reads_declarations_and_refuses_uses() {
    let mut failures = Vec::new();
    for (line, name, expected) in [
        (r#"argparse::ArgumentParser program("test");"#, "program", Some(("argparse::ArgumentParser", false))),
        ("const Argument &argument)", "argument", Some(("Argument", false))),
        ("NArgsRange m_num_args_range{1, 1};", "m_num_args_range", Some(("NArgsRange", false))),
        ("auto &group = program.add_mutually_exclusive_group();", "group", Some(("auto", false))),
        ("Iterator* const iter = x;", "iter", Some(("Iterator", true))),
        ("std::map<std::pair<int, String>, int> m;", "m", Some(("std::map", false))),
        ("for (const auto &arg : args)", "arg", Some(("auto", false))),
        ("for (ConformanceTestSuite *suite : suites) {", "suite", Some(("ConformanceTestSuite", true))),
        ("::upb::Arena arena;", "arena", Some(("::upb::Arena", false))),
        ("SkipList<Key, Cmp> :: Iterator iter(list);", "iter", Some(("SkipList::Iterator", false))),
        ("Arena* PROTOBUF_NULLABLE arena)", "arena", Some(("Arena", true))),
        ("VersionSet* const versions_ GUARDED_BY(mutex_);", "versions_", Some(("VersionSet", true))),
        ("std::vector<Foo*> items;", "items", Some(("std::vector", false))),
        ("Slice const& key", "key", Some(("Slice", false))),
        ("return program;", "program", None),
        ("program.parse_args();", "program", None),
        ("x.program = 1;", "program", None),
        ("self->program;", "program", None),
        ("program(argc, argv);", "program", None),
        ("run(program);", "program", None),
        ("delete program;", "program", None),
        ("std::function<void()> cb;", "cb", None),
        ("int programs = 0;", "program", None),
    ] {
        let actual = cpp_declarator_type(line, name);
        let expected = expected.map(|(written, pointer)| (written.to_owned(), pointer));
        if actual != expected {
            failures.push((line, expected, actual));
        }
    }
    assert!(failures.is_empty(), "failed rows (line, expected, actual): {failures:?}");
}
