// codechi:test zit
use super::scope_changes::scope_changes;
use crate::engine::engine_test_support::built;

#[test]
fn scope_changes_combines_new_paths_and_held_removals_in_order() {
    for (stored, walked, held, expected) in [
        (vec!["a.ts"], vec!["a.ts"], vec!["a.ts"], vec![]),
        (vec!["a.ts"], vec![], vec![], vec![]),
        (vec!["a.ts"], vec![], vec!["a.ts"], vec!["a.ts"]),
        (
            vec!["a.ts", "b.ts", "c.ts"],
            vec!["z.ts", "b.ts", "d.ts"],
            vec!["a.ts", "b.ts"],
            vec!["a.ts", "d.ts", "z.ts"],
        ),
    ] {
        let files: Vec<_> = stored.iter().map(|&path| (path, "export const x = 1;")).collect();
        let (_dir, store) = built("scope_changes", &files);
        let walked = walked.into_iter().map(String::from).collect();
        let changes = scope_changes(&store, &walked, &|path| held.contains(&path)).unwrap();
        assert_eq!(changes, expected, "{stored:?} {walked:?} {held:?}");
    }
}
