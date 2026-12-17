// codechi:test rit
mod integration {
    use super::super::offer_for_repos;
    use crate::index_support::LogStyle;
    use ::cli_support::ASCII_GLYPHS;
    use ::shared::test_support::TempDir;
    use ::source_files::PROJECT_CONFIG_FILENAME;
    use std::io::Cursor;

    const ONE_WARN: &str = "[!] Your .gitignore excludes a nested git repository here, so it was not indexed: child.\n";
    fn one_hint() -> String {
        format!("[i] If it's your code, add it to {PROJECT_CONFIG_FILENAME} and re-index:\n[i]   {{ \"includeIgnored\": [\"/child/\"] }}\n")
    }
    fn one_prompt() -> String {
        format!("Index it now? Adds it to {PROJECT_CONFIG_FILENAME}. (Y/n) \n")
    }

    /// The not-interactive (eight repos), `n` and EOF paths of the fork's offer (codegraph.ts:595-619): the warning,
    /// the prompt when interactive, and the hint, with no reindex and no project config written. The accepting path and
    /// the one-repo not-interactive path run for real in crates/tessera/tests/cli/ignored_repo_offer.rs.
    #[test]
    fn zit_the_offer_warns_and_hints_and_a_declined_prompt_writes_nothing() {
        let eight: Vec<String> = (1..=8).map(|n| format!("r{n}/")).collect();
        let rows: [(&str, Vec<String>, bool, &str, String); 3] = [
            ("eight repos, not interactive", eight, false, "", format!(concat!(
                "[!] Your .gitignore excludes 8 nested git repositories here, so they were not indexed: ",
                "r1, r2, r3, r4, r5, r6 (+2 more).\n",
                "[i] If they're your code, add them to {} and re-index:\n",
                "[i]   {{ \"includeIgnored\": [\"/r1/\", \"/r2/\", \"/r3/\", \"/r4/\", \"/r5/\", \"/r6/\", \"/r7/\", \"/r8/\"] }}\n",
            ), PROJECT_CONFIG_FILENAME)),
            ("one repo, answered no", vec!["child/".into()], true, "n\n", format!("{ONE_WARN}{}{}", one_prompt(), one_hint())),
            ("one repo, EOF", vec!["child/".into()], true, "", format!("{ONE_WARN}{}{}", one_prompt(), one_hint())),
        ];
        for (name, repos, interactive, input, expected) in rows {
            let tmp = TempDir::new("offer-ignored-repos");
            let mut reindex = |_: &mut dyn std::io::Write| -> std::io::Result<::builder::BuildAnswer> {
                panic!("{name}: a declined offer never re-indexes")
            };
            let mut out = Vec::new();
            let answer = offer_for_repos(&tmp.path, &repos, interactive, LogStyle::Plain, &mut reindex,
                &mut Cursor::new(input), &ASCII_GLYPHS, &mut out).unwrap();
            assert!(answer.is_none(), "{name}");
            assert_eq!(String::from_utf8(out).unwrap(), expected, "{name}");
            assert!(!tmp.join("ccting.json").exists(), "{name}");
        }
    }
}
