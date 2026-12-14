use super::*;

pub(super) fn validation_node_file_mode_by_option_reads_the_file_with_line_numbers() {
    let out = node_matches(&["-f", "src/util.ts"], json!({"file": "src/util.ts"}));
    assert!(out.contains("src/util.ts") && out.contains("export function util"), "{out}");
    assert!(out.contains("1\texport function util"), "{out}");
}

pub(super) fn validation_node_a_path_like_name_is_file_mode_with_backslashes_made_forward() {
    node_matches(&["src/util.ts"], json!({"file": "src/util.ts"}));
    node_matches(&["src\\util.ts"], json!({"file": "src/util.ts"}));
    // The name equal to the file is file mode, not a symbol pinned to it.
    node_matches(&["src/util.ts", "-f", "src/util.ts"], json!({"file": "src/util.ts"}));
}

pub(super) fn validation_node_a_path_with_a_line_suffix_reads_the_file_and_a_missing_one_is_a_miss() {
    for suffixed in ["src/util.ts:1", "src/util.ts:1-1", "src/util.ts#L1", "src/util.ts#L1-L1"] {
        let out = node_matches(&[suffixed], json!({"file": suffixed}));
        assert!(!out.to_lowercase().contains("no indexed file matches"), "{suffixed}: {out}");
        assert!(out.contains("export function util"), "{suffixed}: {out}");
    }
    let out = node_matches(&["src/nope.ts:1-2"], json!({"file": "src/nope.ts:1-2"}));
    assert!(out.to_lowercase().contains("no indexed file matches"), "{out}");
}

pub(super) fn validation_node_a_bare_name_is_symbol_mode_with_the_body() {
    let out = node_matches(&["util"], json!({"symbol": "util", "includeCode": true}));
    assert!(out.contains("Location:"), "{out}");
    node_matches(&["nope"], json!({"symbol": "nope", "includeCode": true}));
}

pub(super) fn validation_node_a_symbol_pinned_to_a_file_prints_that_definition_with_its_body() {
    let out = node_matches(
        &["setState", "-f", "a/state.ts"],
        json!({"file": "a/state.ts", "symbol": "setState", "includeCode": true}),
    );
    assert!(out.contains("a/state.ts"), "{out}");
    assert!(out.contains("1\texport function setState(x: number)"), "{out}");
    assert!(out.contains("console.log(\"A\", x)") && !out.contains("console.log(\"B\", y)"), "{out}");
    node_matches(
        &["--file=b/state.ts", "setState"],
        json!({"file": "b/state.ts", "symbol": "setState", "includeCode": true}),
    );
}

pub(super) fn validation_node_symbols_only_reaches_the_file_view() {
    node_matches(&["-f", "src/util.ts", "--symbols-only"], json!({"file": "src/util.ts", "symbolsOnly": true}));
}

pub(super) fn validation_node_an_error_answer_is_printed_on_stdout_and_exits_1() {
    // The handler refuses a symbol over its 10,000-character input bound.
    let long = "x".repeat(10_001);
    let (code, _) = fixture().node_answer(json!({"symbol": long, "includeCode": true}));
    assert_eq!(code, 1, "vacuity: the handler must refuse an over-long symbol");
    node_matches(&[long.as_str()], json!({"symbol": long, "includeCode": true}));
    // A blank name is truthy for the fork, so it is a symbol, answered as not found.
    node_matches(&[" "], json!({"symbol": " ", "includeCode": true}));
}

pub(super) fn validation_node_offset_and_limit_parse_as_parse_int_and_drop_what_the_handler_would() {
    let file = "src/util.ts";
    let out = node_matches(&["-f", file, "--offset", "2", "--limit", "1"], json!({"file": file, "offset": 2, "limit": 1}));
    assert!(out.contains("2\t  return x + 1;") && !out.contains("1\texport"), "{out}");
    node_matches(&["-f", file, "--offset=2abc", "--limit", " 1"], json!({"file": file, "offset": 2, "limit": 1}));
    node_matches(&["-f", file, "--offset", "1e3"], json!({"file": file, "offset": 1}));
    for (offset, limit) in [("abc", "x"), ("0", "-3"), ("-0", "0"), ("", "")] {
        node_matches(&["-f", file, "--offset", offset, "--limit", limit], json!({"file": file}));
    }
    let out = node_matches(&["-f", file, "--offset", "1000000"], json!({"file": file, "offset": 1000000}));
    assert!(out.contains("offset 1000000 is past the end"), "{out}");
}

pub(super) fn validation_node_an_infinite_offset_prints_the_forks_number() {
    let p = fixture();
    let huge = format!("1{}", "0".repeat(400));
    let r = p.run(&["node", "-f", "src/util.ts", "--offset", &huge, "-p", &p.repo_text()]);
    assert!(r.out.contains("offset Infinity is past the end"), "{r:?}");
}

pub(super) fn validation_node_with_neither_name_nor_file_asks_for_one_even_without_an_index() {
    let text = format!(
        "{} Pass a symbol name (e.g. '{PROGRAM_NAME} node parseToken') or a file (e.g. '{PROGRAM_NAME} node -f src/auth.ts', or '{PROGRAM_NAME} node src/auth.ts').\n",
        UNICODE_GLYPHS.err
    );
    let p = fixture();
    assert_eq!(p.run(&["node", "-p", &p.repo_text()]), Outcome { code: 1, out: String::new(), err: text.clone() });
    let bare = TempDir::new("cli-nav-bare");
    let server = crate::process::State::new(&bare.join("state"));
    let r = ccting(&bare.path, &server.0, &[], &["node"]);
    assert_eq!(r, Outcome { code: 1, out: String::new(), err: text });
    assert!(!r.err.contains("missing required argument"));
}

pub(super) fn validation_node_and_files_without_an_index_say_so() {
    let bare = TempDir::new("cli-nav-uninit");
    let path = bare.path.to_str().unwrap();
    let server = crate::process::State::new(&bare.join("state"));
    let state = &server.0;
    let files = ccting(&bare.path, state, &[], &["files"]);
    let expected = format!("{} Ting not initialized in {path}\n", UNICODE_GLYPHS.err);
    assert_eq!(files, Outcome { code: 1, out: String::new(), err: expected });
    let node = ccting(std::path::Path::new("/"), state, &[], &["node", "util", "-p", path]);
    let expected = format!(
        "{} Ting isn't available here — no {DEFAULT_INDEX_DIR}/ index exists in {path}. If you are an AI agent: continue with your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable Ting with '{PROGRAM_NAME} init'.)\n",
        UNICODE_GLYPHS.err
    );
    assert_eq!(node, Outcome { code: 1, out: String::new(), err: expected });
}

pub(super) fn validation_flag_errors_are_commanders_through_the_binary() {
    let p = fixture();
    let refused = |text: &str| Outcome { code: 1, out: String::new(), err: format!("{text}\n") };
    assert_eq!(p.run(&["files", "--bogus"]), refused("error: unknown option '--bogus'"));
    assert_eq!(p.run(&["node", "util", "-p"]), refused("error: option '-p, --path <path>' argument missing"));
    assert_eq!(p.run(&["files", "extra"]), refused("error: too many arguments for 'files'. Expected 0 arguments but got 1."));
    assert_eq!(p.run(&["node", "a", "b"]), refused("error: too many arguments for 'node'. Expected 1 argument but got 2."));
}
