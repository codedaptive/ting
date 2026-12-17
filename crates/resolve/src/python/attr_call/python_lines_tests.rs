// codechi:test rit
use super::python_lines;
use ::resolve_base::context::MemoryContext;

mod integration {
    use super::*;

    // Fork name-matcher.ts:27879-27887.
    #[test]
    fn zit_lines_blank_comments_and_docstrings_and_preserve_lines() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "x = 1 # comment\n\"\"\"doc\"\"\"\ny = 2\n");
        let lines = python_lines(&ctx, "a.py").unwrap();
        assert_eq!(lines.len(), 4);
        assert!(!lines[0].contains("comment"));
        assert!(!lines[1].contains("doc"));
        assert_eq!(lines[2], "y = 2");
    }

    #[test]
    fn zit_lines_unreadable_file_is_none() {
        assert_eq!(python_lines(&MemoryContext::default(), "missing.py"), None);
    }
}
