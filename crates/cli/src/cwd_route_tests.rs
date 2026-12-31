// codechi:test zut
//! Which words the cwd route takes: route selection alone, no command runs.

use super::cwd_route::cwd_route;

#[test]
fn zut_words_that_are_not_cwd_commands_have_no_route() {
    for word in ["index", "serve", "bogus", "-x", "--help"] {
        assert!(cwd_route(word, &[]).is_none(), "{word}");
    }
}

#[test]
fn zut_xiu_words_route_to_their_commands_with_their_arguments() {
    let args = vec!["src/a.ts".to_string(), "--json".to_string()];
    let rows: [(&str, usize); 9] = [
        ("symbol", ::cli_host::tool_forms::symbol_command as *const () as usize),
        ("symbols-in", ::cli_host::tool_forms::symbols_in_command as *const () as usize),
        ("changed", ::cli_host::tool_forms::changed_command as *const () as usize),
        ("references", ::cli_host::tool_forms::references_command as *const () as usize),
        ("reachable", ::cli_host::tool_forms::reachable_command as *const () as usize),
        ("orphaned-by", ::cli_host::tool_forms::orphaned_by_command as *const () as usize),
        ("module-path", ::cli_host::tool_forms::module_path_command as *const () as usize),
        ("imports", ::cli_host::tool_forms::imports_command as *const () as usize),
        ("inline-check", ::cli_host::tool_forms::inline_check_command as *const () as usize),
    ];
    for (word, want) in rows {
        let (command, routed) = cwd_route(word, &args).expect(word);
        assert_eq!((command as usize, routed), (want, args.clone()), "{word}");
    }
}
