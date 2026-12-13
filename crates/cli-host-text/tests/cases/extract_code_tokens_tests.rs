use cli_host_text::extract_code_tokens;

#[test]
fn zut_extracts_camel_pascal_snake_call_and_member_tokens() {
    assert!(extract_code_tokens("prepareArticlePublish 的调用链").contains(&"prepareArticlePublish".to_string()));
    assert!(extract_code_tokens("看看 get_user 这段逻辑").contains(&"get_user".to_string()));
    assert!(extract_code_tokens("render() 在哪触发").contains(&"render".to_string()));
    assert_eq!(extract_code_tokens("user.login 做了什么"), ["user", "login"]);
    assert!(extract_code_tokens("看看 UserService").contains(&"UserService".to_string()));
}

#[test]
fn prose_and_document_filenames_are_excluded_by_case_insensitive_suffix() {
    for prompt in ["fix typo in readme", "fix the typo in README.md", "bump the version in package.json", "water the flower"] {
        assert!(extract_code_tokens(prompt).is_empty(), "{prompt}");
    }
    assert!(extract_code_tokens("read README.MD").is_empty());
    assert_eq!(extract_code_tokens("read foo.mdMore"), ["mdMore", "foo"]);
}

#[test]
fn zut_non_ascii_letters_do_not_extend_ascii_identifier_runs() {
    assert_eq!(extract_code_tokens("fooBaréthing()"), ["fooBar", "thing"]);
}

#[test]
fn zut_tokens_are_deduplicated_in_pass_and_insertion_order() {
    assert_eq!(extract_code_tokens("run() user.login fooBar fooBar() user.login"), ["fooBar", "run", "user", "login"]);
}
