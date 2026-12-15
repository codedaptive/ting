//! Which words the cwd route takes: route selection alone, no command runs.

use cli_routes::cwd_route;

#[test]
fn zut_xiu_words_route_to_their_commands_with_their_arguments() {
    let args = vec!["src/a.ts".to_string(), "--json".to_string()];
    let rows: [(&str, usize); 10] = [
        ("symbol", ::cli_host_xiu::symbol_command as *const () as usize),
        ("symbols-in", ::cli_host_xiu::symbols_in_command as *const () as usize),
        ("changed", ::cli_host_xiu::changed_command as *const () as usize),
        ("refactor-candidates", ::cli_host::command as *const () as usize),
        ("references", ::cli_host_xiu::references_command as *const () as usize),
        ("reachable", ::cli_host_xiu::reachable_command as *const () as usize),
        ("orphaned-by", ::cli_host_xiu::orphaned_by_command as *const () as usize),
        ("module-path", ::cli_host_xiu::module_path_command as *const () as usize),
        ("imports", ::cli_host_xiu::imports_command as *const () as usize),
        ("inline-check", ::cli_host_xiu::inline_check_command as *const () as usize),
    ];
    for (word, want) in rows {
        let (command, routed) = cwd_route(word, &args).expect(word);
        let cli_routes::CwdCommand::Remote(command) = command else { panic!("{word} must contact the server") };
        assert_eq!((command as usize, routed), (want, args.clone()), "{word}");
    }
}
