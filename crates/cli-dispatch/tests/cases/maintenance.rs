use cli_dispatch::{run, Host};
use cli_install_fake::FakeInstallSystem;
use cli_request_fake::no_contact;

#[test]
fn maintenance_receives_only_its_own_arguments_and_returns_its_status() {
    let host = Host {
        parent_pid: || 42,
        hook: |_, _| panic!("unexpected hook"),
        savings: |_, _, period, visit| {
            assert_eq!(period.as_secs(), 86400);
            visit("/repo".into(), 12);
            Ok(())
        },
        daemon: |_, _, _, _, _| panic!("unexpected daemon"),
        builder: |_, _, _, _| panic!("unexpected builder"),
        serve: |_, _, _, _, _, _, _| panic!("unexpected server"),
        botlink: |_, _, _, _, _| panic!("unexpected botlink"),
        maintenance: |command, args, cwd, _, _, _, _, _, _| {
            assert!(cwd.is_absolute());
            match command {
                "init" => { assert_eq!(args, ["-q"]); 1 }
                "uninit" => { assert_eq!(args, ["--help"]); 0 }
                "sync" | "index" => { assert_eq!(args, ["src"]); 3 }
                _ => panic!("unexpected command"),
            }
        },
    };
    for (words, expected) in [
        ("help uninit", 0), ("init -q", 1), ("sync --color src", 3), ("index src --no-color", 3),
        ("help stats", 0), ("stats --json --since 24h", 0), ("stats --since junk", 1),
        ("bogus", 1), ("--mcp", 1), ("", 1),
    ] {
        let args = words.split_whitespace().map(String::from).collect();
        assert_eq!(run(args, &host, &no_contact(), Box::new(FakeInstallSystem::new())), expected, "{words}");
    }
}
