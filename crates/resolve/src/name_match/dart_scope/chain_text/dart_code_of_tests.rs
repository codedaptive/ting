// codechi:test rit
use super::dart_code_of;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::context_of;

mod integration {
    use super::*;

    #[test]
    fn zit_dart_code_of_blanks_text_and_resolves_part_paths() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("lib/sub/a.dart", "part '../b.dart';\npart of './main.dart';\n");
        let code = dart_code_of("lib/sub/a.dart", &ctx, &ExactNameMemo::default()).unwrap();
        assert_eq!(code.text, "part '         ';\npart of '           ';\n");
        assert_eq!(code.line_starts, vec![0, 18, 41]);
        assert_eq!(code.parts, vec!["lib/b.dart"]);
        assert_eq!(code.part_of.as_deref(), Some("lib/sub/main.dart"));
    }

    #[test]
    fn zit_dart_code_of_missing_file_is_none() {
        assert!(dart_code_of("missing.dart", &context_of(vec![]), &ExactNameMemo::default()).is_none());
    }

    #[test]
    fn zit_dart_code_of_memoizes_by_path() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("a.dart", "first();");
        let memo = ExactNameMemo::default();
        let first = dart_code_of("a.dart", &ctx, &memo).unwrap();
        ctx.add_file("a.dart", "second();");
        assert_eq!(dart_code_of("a.dart", &ctx, &memo).unwrap().text, "first();");
        assert_eq!(first.line_starts, vec![0]);
    }
}
