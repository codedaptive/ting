// codechi:test zit
use super::{harness::Harness, install_location::InstallLocation, install_mode::InstallMode, parse_install_args::parse_install_args};

fn args(values: &[&str]) -> Vec<String> { values.iter().map(|v| (*v).to_owned()).collect() }

#[test]
fn zut_defaults_and_flags() {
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
}

#[test]
fn zut_alternate_forms_and_modes() {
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
        (vec!["--target", "cursor"], "cursor is no longer offered; Grok Build is 'grok'"),
        (vec!["--target", "bogus"], "unknown harness 'bogus' (known: claude, codex, grok)"),
        (vec!["--mode", "bogus"], "--mode must be skill, mcp or both"),
        (vec!["--location", "bogus"], "--location must be global or local"),
        (vec!["--bogus"], "unknown option '--bogus'"),
        (vec!["--short-name"], "unknown option '--short-name'"),
    ] { assert_eq!(parse_install_args(&args(&input)).err().unwrap(), expected); }
}
