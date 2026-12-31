// codechi:test rit
use super::dart_library_files;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::context_of;

mod integration {
    use super::*;

    #[test]
    fn zit_part_sees_parent_and_sibling_parts() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("lib/main.dart", "part 'a.dart';\npart 'b.dart';\n");
        ctx.add_file("lib/a.dart", "part of 'main.dart';\n");
        ctx.add_file("lib/b.dart", "part of 'main.dart';\n");
        let files = super::dart_library_files("lib/a.dart", &ctx, &ExactNameMemo::default());
        assert_eq!(files.len(), 3);
        assert!(files.contains("lib/a.dart"));
        assert!(files.contains("lib/main.dart"));
        assert!(files.contains("lib/b.dart"));
    }

    // Fork name-matcher.ts:5469-5470: a named part-of does not identify its parent here.
    #[test]
    fn zit_fork_bug_named_part_of_does_not_find_parent() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("lib/main.dart", "library example;\npart 'a.dart';\n");
        ctx.add_file("lib/a.dart", "part of example;\n");
        let files = super::dart_library_files("lib/a.dart", &ctx, &ExactNameMemo::default());
        assert_eq!(files.len(), 1);
        assert!(files.contains("lib/a.dart"));
    }
}
