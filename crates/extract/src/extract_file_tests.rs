// codechi:test rit
use super::extract_file;
use ::extract_base::KernelError;
use ::extract_base::KERNEL_LANGUAGES;
use ::extract_base::TS_SIDE_LANGUAGES;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn every_kernel_language_dispatches_and_decodes_its_file_node() {
    for language in KERNEL_LANGUAGES {
        let path = format!("src/empty.{language}");
        let result = extract_file(&path, "", language).unwrap_or_else(|e| panic!("{language}: {e}"));
        let file = &result.nodes[0];
        assert_eq!(file.kind, NodeKind::File, "{language}");
        assert_eq!(file.id, format!("file:{path}"), "{language}");
        assert_eq!(file.name, format!("empty.{language}"), "{language}");
        assert_eq!(file.qualified_name, path, "{language}");
        assert_eq!(file.language, language, "{language}");
        assert!(result.duration_ms >= 0.0);
    }
}

#[test]
fn a_small_go_file_gives_nodes_edges_and_references() {
    let src = "package main\n\nfunc helper() int { return 1 }\n\nfunc main() { helper() }\n";
    let result = extract_file("cmd/main.go", src, Language::Go).unwrap();
    let functions: Vec<&str> =
        result.nodes.iter().filter(|n| n.kind == NodeKind::Function).map(|n| n.name.as_str()).collect();
    assert_eq!(functions, vec!["helper", "main"]);
    assert!(result.edges.iter().any(|e| e.kind == EdgeKind::Contains && e.source == "file:cmd/main.go"));
    let call = result.unresolved_references.iter().find(|r| r.reference_name == "helper").expect("call ref");
    let main_id = &result.nodes.iter().find(|n| n.name == "main").unwrap().id;
    assert_eq!(&call.from_node_id, main_id);
    assert_eq!(call.line, 5);
}

#[test]
fn a_language_the_kernel_does_not_handle_is_unsupported() {
    for language in TS_SIDE_LANGUAGES.iter().copied().chain([Language::Unknown]) {
        assert_eq!(extract_file("a.x", "x", language), Err(KernelError::Unsupported(language)));
    }
}

#[test]
fn a_parse_error_is_a_defer() {
    match extract_file("Broken.java", "class Broken { void f( }", Language::Java) {
        Err(KernelError::Defer(message)) => assert!(message.starts_with("defer:"), "{message}"),
        other => panic!("expected a defer, got {other:?}"),
    }
}

#[test]
#[ignore = "starts a thread"]
fn nesting_deeper_than_the_stack_allows_is_a_defer_not_a_crash() {
    // 1 MiB stack, as the kernel's own stack-guard tests use: without the guard this walk overflows the thread.
    let depth = 30_000;
    let src = format!("void foo(void) {{\n{}{}\n}}\n", "{".repeat(depth), "}".repeat(depth));
    let outcome = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(move || extract_file("deep.c", &src, Language::C))
        .expect("spawn")
        .join()
        .expect("extraction thread panicked");
    match outcome {
        Err(KernelError::Defer(message)) => assert!(message.starts_with("defer:"), "{message}"),
        other => panic!("expected a defer, got {:?}", other.map(|r| r.nodes.len())),
    }
}
