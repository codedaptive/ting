mod errors;
mod render;

#[test]
fn status_normalizes_version_stamps_and_omits_unknown_language_coverage() {
    for (stamp, expected) in [("v1", "Ting v1"), ("vv1", "Ting vv1"), ("", "an earlier Ting version")] {
        let mut facts = render::facts();
        facts.running_version = stamp.into();
        facts.built_with_version = Some(stamp.into());
        facts.parsed_by_language.clear();
        let text = tool_status_report::render_status(&facts, None);
        assert!(
            text.contains(&format!("**Index built with:** {expected} (extraction 28)")),
            "{text}"
        );
        let running = if stamp.is_empty() { "v" } else { stamp };
        assert!(text.contains(&format!("**Running Ting:** {running} (extraction 28)")));
        assert!(!text.contains("with symbols"));
    }
}
