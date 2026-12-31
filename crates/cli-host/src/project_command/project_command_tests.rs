// codechi:test rit
mod integration {
    use super::super::project_command::project_command;
    use ::cli_support::{ServeEnv, ASCII_GLYPHS};
    use ::shared::PROGRAM_NAME;
    use std::path::Path;

    fn project_help_text() -> String {
        format!("Usage: {PROGRAM_NAME} project [options] [command]\n\nList, seed, pin, unpin or unregister the projects Ting manages\n\nOptions:\n  -h, --help                   display help for command\n\nCommands:\n  list [options]               List registered projects\n  seed <path>                  Records nothing: a folder's chain comes from\n                               version control\n  register [options] <folder>  Records nothing: a folder's chain comes from\n                               version control\n  pin <path>                   Records nothing: a folder's chain comes from\n                               version control\n  unpin <path>                 Records nothing: a folder's chain comes from\n                               version control\n  remove <path>                Unregister a project (deletes nothing)\n  help [command]               display help for command\n")
    }

    fn run(args: &[&str], env: &ServeEnv) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = project_command(&args, Path::new("/"), env, &ASCII_GLYPHS, &mut out, &mut err);
        (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn zit_help_goes_to_stdout_before_state_dir_validation() {
        let env = ServeEnv { state_dir: Some("rel".into()), ..ServeEnv::default() };
        assert_eq!(run(&["--help"], &env), (0, project_help_text(), String::new()));
    }

    #[test]
    fn zit_parse_error_goes_to_stderr_before_state_dir_validation() {
        let env = ServeEnv { state_dir: Some("rel".into()), ..ServeEnv::default() };
        assert_eq!(run(&["pin"], &env), (1, String::new(), "error: missing required argument 'path'\n".into()));
    }

    #[test]
    fn zit_bare_project_prints_help_to_stderr() {
        let env = ServeEnv { state_dir: Some("rel".into()), ..ServeEnv::default() };
        assert_eq!(run(&[], &env), (1, String::new(), project_help_text()));
    }

    #[test]
    fn zit_relative_state_dir_is_rejected_before_registry_access() {
        let env = ServeEnv { state_dir: Some("rel".into()), ..ServeEnv::default() };
        assert_eq!(run(&["list"], &env), (1, String::new(), "error: CCTING_STATE_DIR must be an absolute path (it is \"rel\"); set it to an absolute path, or unset it to use $XDG_STATE_HOME/ccting or ~/.local/state/ccting.\n".into()));
    }

    use ::shared::test_support::TempDir;
    use ::store::location::database_path;
    use tool_support::project::test_project::TestProject;

    /// An indexed root holding `app.ts`, as the fork's project-cli.test.ts fixture makes it (4fdda779 :53-59). The
    /// state dir in a temp folder of its own, used as the working directory too, is this fixture's choice: the fork
    /// keeps the default state dir under the home directory and runs in the temp folder that holds the root. Every
    /// test passes the root as an absolute path, so the working directory does not change the answer.
    struct Fixture {
        state: TempDir,
        project: TestProject,
        env: ServeEnv,
    }

    fn fixture(label: &str) -> Fixture {
        let state = TempDir::new(&format!("project-cli-{label}"));
        let project = TestProject::with_rows(&format!("project-cli-{label}"), &[], &[], &[], false);
        std::fs::write(project.root().join("app.ts"), "export function appSymbol() { return 1; }\n").unwrap();
        let env = ServeEnv { state_dir: Some(state.path.display().to_string()), ..ServeEnv::default() };
        Fixture { state, project, env }
    }

    impl Fixture {
        fn run(&self, args: &[&str]) -> (i32, String, String) {
            let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let status = project_command(&args, &self.state.path, &self.env, &ASCII_GLYPHS, &mut out, &mut err);
            (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
        }

        fn root(&self) -> String {
            self.project.root().display().to_string()
        }

        fn list_json(&self) -> Vec<serde_json::Value> {
            let (status, out, err) = self.run(&["list", "--json"]);
            assert_eq!((status, err.as_str()), (0, ""));
            let mut listing: serde_json::Value = serde_json::from_str(&out).unwrap();
            serde_json::from_value(listing["projects"].take()).unwrap()
        }
    }

    #[test]
    fn rit_legacy_project_commands_record_nothing() {
        use ::server_core::protocol::ToolRegistry;
        use ::server_host::daemon::{Daemon, ServerPaths};

        let f = fixture("registration");
        let paths = ServerPaths::for_state_dir(&f.state.path).unwrap();
        let engine = crate::serve_engine(::std::sync::Arc::new(::source_files::DiskFileSource), ToolRegistry::new(), None, None, &f.state.path);
        let daemon = Daemon::start(&paths, engine, env!("CARGO_PKG_VERSION"), None).unwrap();
        let root = f.root();
        for args in [
            &["seed", root.as_str()][..],
            &["pin", &root],
            &["unpin", &root],
            &["register", &root, "--base", "base"],
        ] {
            let (code, out, err) = f.run(args);
            assert_eq!((code, err.as_str()), (0, ""), "{args:?}");
            assert_eq!(out, "[OK] Registration is no longer needed, because a folder's chain comes from version control.\n", "{args:?}");
            assert!(f.list_json().is_empty(), "{args:?}");
        }
        daemon.stop();
    }

    #[test]
    fn rit_remove_unregisters_the_root_and_deletes_nothing() {
        let f = fixture("remove");
        ::builder::registry::pin_project(&f.state.path, f.project.root()).unwrap();
        assert_eq!(f.run(&["remove", &f.root()]), (0, format!("[OK] Unregistered {}\n", f.root()), String::new()));
        assert!(f.list_json().is_empty());
        assert!(database_path(f.project.root()).exists());
        assert!(f.project.root().join("app.ts").exists());
    }
}
