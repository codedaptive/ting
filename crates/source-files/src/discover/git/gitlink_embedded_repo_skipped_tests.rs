// codechi:test rit
use crate::discover::default_ignore_patterns;
use crate::discover::defaults_only_ignore;
use ::shared::GitignoreRules;
use crate::discover::gitlink_embedded_repo_skipped;
use crate::discover::DefaultIgnore;

fn repo_ignore(lines: &[&str]) -> DefaultIgnore {
    let mut all = default_ignore_patterns();
    all.extend(lines.iter().map(|l| l.to_string()));
    DefaultIgnore { rules: GitignoreRules::from_lines(&all), project_rules: Some(GitignoreRules::from_lines(lines)) }
}

#[test]
fn skips_default_ignored_and_gitignored_gitlinks_unless_opted_in() {
    let defaults = defaults_only_ignore();
    let repo = repo_ignore(&["benchmark/repos/"]);
    assert!(gitlink_embedded_repo_skipped("vendor/pkg/", "", &defaults, &repo, None));
    assert!(!gitlink_embedded_repo_skipped("external/tool/", "", &defaults, &repo, None));
    assert!(gitlink_embedded_repo_skipped("benchmark/repos/ref/", "", &defaults, &repo, None));
    let opt_in = GitignoreRules::from_lines(&["benchmark/repos/"]);
    assert!(!gitlink_embedded_repo_skipped("benchmark/repos/ref/", "", &defaults, &repo, Some(&opt_in)));
    let nested_opt_in = GitignoreRules::from_lines(&["/outer/benchmark/"]);
    assert!(!gitlink_embedded_repo_skipped("benchmark/repos/ref/", "outer/", &defaults, &repo, Some(&nested_opt_in)));
    assert!(gitlink_embedded_repo_skipped("vendor/pkg/", "", &defaults, &repo, Some(&GitignoreRules::from_lines(&["vendor/"]))));
}
