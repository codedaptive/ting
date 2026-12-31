// codechi:test rit
use super::dart_import_prefixes;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::context_of;

mod integration {
    use super::*;

    #[test]
    fn zit_part_inherits_library_prefixes_including_deferred_import() {
        let mut ctx = context_of(vec![]);
        ctx.add_file("lib/main.dart", "import 'a.dart' as a;\nimport 'b.dart' deferred as later;\npart 'part.dart';\n");
        ctx.add_file("lib/part.dart", "part of 'main.dart';\n");
        ctx.add_file("lib/a.dart", "");
        ctx.add_file("lib/b.dart", "");
        let prefixes = super::dart_import_prefixes("lib/part.dart", &ctx, &ExactNameMemo::default());
        assert_eq!(prefixes.len(), 2);
        assert!(prefixes.contains("a"));
        assert!(prefixes.contains("later"));
    }
}
