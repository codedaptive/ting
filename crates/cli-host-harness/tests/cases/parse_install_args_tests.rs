use cli_host_harness::{Harness, InstallLocation, InstallMode, parse_install_args};

fn args(values: &[&str]) -> Vec<String> { values.iter().map(|v| (*v).to_owned()).collect() }

#[test]
fn install_accepts_short_long_and_attached_switches_for_its_modes() {
    let opts = parse_install_args(&args(&[])).ok().unwrap();
    assert!(opts.targets.is_none() && opts.mode.is_none());
    assert!(matches!(opts.location, InstallLocation::Global));
    assert!(!opts.yes && !opts.no_place && !opts.help);
    let opts = parse_install_args(&args(&["--target=claude,codex,grok", "--mode", "skill", "--location", "local", "-y", "--no-place", "-h"])).ok().unwrap();
    let targets = opts.targets.unwrap();
    assert!(matches!(targets.as_slice(), [Harness::Claude, Harness::Codex, Harness::Grok]));
    assert!(matches!(opts.mode, Some(InstallMode::Skill)));
    assert!(matches!(opts.location, InstallLocation::Local));
    assert!(opts.yes && opts.no_place && opts.help);
    for (mode, expected) in [("mcp", 2), ("both", 3)] {
        let opts = parse_install_args(&args(&["--target", "codex", "--mode", mode, "--location", "global", "--yes", "--help"])).ok().unwrap();
        assert!(matches!(opts.targets.unwrap().as_slice(), [Harness::Codex]));
        assert!(matches!((expected, opts.mode), (2, Some(InstallMode::Mcp)) | (3, Some(InstallMode::Both))));
        assert!(matches!(opts.location, InstallLocation::Global));
        assert!(opts.yes && opts.help);
    }
}

#[test]
fn zut_rejects_invalid_options_with_exact_errors() {
    for (input, expected) in [
        (vec!["--target", "bogus"], "unknown harness 'bogus' (known: claude, codex, grok)"),
        (vec!["--mode", "bogus"], "--mode must be skill, mcp or both"),
        (vec!["--location", "bogus"], "--location must be global or local"),
        (vec!["--bogus"], "unknown option '--bogus'"),
        (vec!["--short-name"], "unknown option '--short-name'"),
    ] { assert_eq!(parse_install_args(&args(&input)).err().unwrap(), expected); }
}

#[test]
fn mandatory_values_and_exact_harness_ids() {
    for name in ["--target", "--location", "--mode"] {
        assert_eq!(parse_install_args(&args(&[name])).err(), Some(format!("{name} needs a value")));
    }
    for harness in Harness::ALL {
        assert_eq!(Harness::from_id(harness.id()), Some(harness));
    }
    for id in ["", "CLAUDE", " grok", "cursor", "unknown"] {
        assert_eq!(Harness::from_id(id), None);
    }
}

#[test]
fn interactive_mode_defaults_to_both() {
    use InstallMode::*;
    for (input, mode) in [(" 1 \n", Skill), ("2\n", Mcp), ("3\n", Both), ("", Both), ("\n", Both), ("x\n", Both)] {
        let mut output = vec![];
        assert_eq!(cli_host_harness::pick_mode(&mut input.as_bytes(), &mut output), mode);
        assert_eq!(output, b"Wire: 1. skill  2. MCP server  3. both [3]\n");
    }
}
