//! The project config's (`PROJECT_CONFIG_FILENAME`) `deprioritize`, end to end. In these fixtures, the `search` tool
//! and explore's context retrieval (`find_relevant_context`) rank the configured helper below the product while keeping it findable.
//! Patterns are trimmed by the config owner, gitignore-matched by ranking consumers and reloaded when the file changes.
//! The helper's path names the query, so before the config it ranks first; only the config changes between calls.

use super::deprioritize_fixture::{
    appears_before, explore_root_files, explore_roots_for, remove_config, repo, repo_with, search_text,
    search_text_for, write_config, HELPER, OTHER_HELPER, PRODUCT,
};
use super::indexed_repo::IndexedRepo;
use ::tool_support::project::IndexedProject;

fn rank(files: &[String], path: &str) -> usize {
    files
        .iter()
        .position(|file| file == path)
        .unwrap_or_else(|| panic!("{path} is not a root in {files:?}"))
}

/// Assert `first` precedes `second` in server search and in context retrieval over `project`, kept open across config steps.
fn ranks_first(repo: &IndexedRepo, project: &IndexedProject, first: &str, second: &str, step: &str) {
    let text = search_text(repo);
    assert!(appears_before(&text, first, second), "{step}, search:\n{text}");
    let roots = explore_roots_for(project, "usage");
    assert!(rank(&roots, first) < rank(&roots, second), "{step}, explore: {roots:?}");
}

fn rit_deprioritize_config_search_ranks_the_product_function_above_the_helper() {
    let repo = repo("deprioritize-search");
    let before = search_text(&repo);
    assert!(appears_before(&before, HELPER, PRODUCT), "control:\n{before}");
    write_config(&repo, r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_001);
    let after = search_text(&repo);
    assert!(appears_before(&after, PRODUCT, HELPER), "{after}");
}

fn rit_deprioritize_config_explore_context_ranks_the_product_root_above_the_helper() {
    let repo = repo("deprioritize-explore");
    let before = explore_root_files(&repo);
    assert!(rank(&before, HELPER) < rank(&before, PRODUCT), "control: {before:?}");
    write_config(&repo, r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_002);
    let after = explore_root_files(&repo);
    assert!(rank(&after, PRODUCT) < rank(&after, HELPER), "{after:?}");
}

fn rit_deprioritize_config_keeps_the_helper_findable_in_search_and_explore() {
    let repo = repo("deprioritize-findable");
    write_config(&repo, r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_003);
    assert!(search_text(&repo).contains(HELPER));
    assert!(explore_root_files(&repo).iter().any(|file| file == HELPER));
    let by_name = search_text_for(&repo, "usageMeter");
    assert!(by_name.contains(PRODUCT), "competitor still present:\n{by_name}");
    let targeted = search_text_for(&repo, "usageMeter path:usage_calc");
    assert!(targeted.contains(HELPER), "targeted search:\n{targeted}");
    let project = repo.project();
    let roots = explore_roots_for(&project, "usageMeter optional-skills/usage/scripts/usage_calc.ts");
    assert!(roots.iter().any(|file| file == HELPER), "targeted explore: {roots:?}");
}

fn rit_deprioritize_config_trims_patterns_and_keeps_the_valid_ones_beside_invalid_entries() {
    let repo = repo("deprioritize-trim");
    write_config(
        &repo,
        r#"{"deprioritize": ["", 42, "   ", "  optional-skills/  "]}"#,
        1_900_000_004,
    );
    assert!(appears_before(&search_text(&repo), PRODUCT, HELPER));
}

fn rit_deprioritize_config_a_parent_ignored_by_a_pattern_keeps_its_file_ignored_under_a_negation() {
    let repo = repo("deprioritize-parent");
    write_config(
        &repo,
        r#"{"deprioritize": ["optional-skills/", "!optional-skills/usage/scripts/usage_calc.ts"]}"#,
        1_900_000_005,
    );
    assert!(appears_before(&search_text(&repo), PRODUCT, HELPER));
}

fn rit_deprioritize_config_a_negation_re_includes_a_file_whose_parent_is_not_ignored() {
    let repo = repo_with(
        "deprioritize-negation",
        &[(OTHER_HELPER, "export function usageMeter(): number {\n  return 1;\n}\n")],
    );
    write_config(
        &repo,
        r#"{"deprioritize": ["optional-skills/usage/scripts/*", "!optional-skills/usage/scripts/usage_calc.ts"]}"#,
        1_900_000_006,
    );
    let text = search_text(&repo);
    assert!(appears_before(&text, HELPER, PRODUCT), "re-included helper:\n{text}");
    assert!(appears_before(&text, PRODUCT, OTHER_HELPER), "deprioritized sibling:\n{text}");
}

fn rit_deprioritize_config_long_lived_project_reloads_added_changed_emptied_cleared_and_malformed_config() {
    let repo = repo("deprioritize-reload");
    let project = repo.project();
    ranks_first(&repo, &project, HELPER, PRODUCT, "no config");
    write_config(&repo, r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_010);
    ranks_first(&repo, &project, PRODUCT, HELPER, "config added");
    write_config(&repo, r#"{"deprioritize": ["apps/"]}"#, 1_900_000_011);
    ranks_first(&repo, &project, HELPER, PRODUCT, "config changed");
    write_config(&repo, r#"{"deprioritize": []}"#, 1_900_000_012);
    ranks_first(&repo, &project, HELPER, PRODUCT, "config emptied");
    write_config(&repo, r#"{"deprioritize": ["#, 1_900_000_013);
    ranks_first(&repo, &project, HELPER, PRODUCT, "config malformed");
    remove_config(&repo);
    ranks_first(&repo, &project, HELPER, PRODUCT, "config removed");
}

fn rit_deprioritize_config_a_non_array_value_leaves_the_baseline_order() {
    let repo = repo("deprioritize-non-array");
    write_config(&repo, r#"{"deprioritize": "optional-skills/"}"#, 1_900_000_020);
    assert!(appears_before(&search_text(&repo), HELPER, PRODUCT));
}

fn rit_deprioritize_config_an_empty_pattern_list_leaves_the_search_text_unchanged() {
    let repo = repo("deprioritize-empty");
    let without = search_text(&repo);
    write_config(&repo, r#"{"deprioritize": []}"#, 1_900_000_021);
    assert_eq!(search_text(&repo), without);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_deprioritize_config_search_ranks_the_product_function_above_the_helper,
        rit_deprioritize_config_explore_context_ranks_the_product_root_above_the_helper,
        rit_deprioritize_config_keeps_the_helper_findable_in_search_and_explore,
        rit_deprioritize_config_trims_patterns_and_keeps_the_valid_ones_beside_invalid_entries,
        rit_deprioritize_config_a_parent_ignored_by_a_pattern_keeps_its_file_ignored_under_a_negation,
        rit_deprioritize_config_a_negation_re_includes_a_file_whose_parent_is_not_ignored,
        rit_deprioritize_config_long_lived_project_reloads_added_changed_emptied_cleared_and_malformed_config,
        rit_deprioritize_config_a_non_array_value_leaves_the_baseline_order,
        rit_deprioritize_config_an_empty_pattern_list_leaves_the_search_text_unchanged,
    );
}
