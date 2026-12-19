// codechi:test zut
use super::ColdContext;
use crate::context::ResolutionContext;
use std::path::Path;
use std::sync::Arc;

#[test]
fn lines_share_small_text_only() {
    let ctx = ColdContext::new(Path::new("."), &[], &[], &[], &[]);
    for (len, shared) in [(262144, true), (262145, false)] {
        let path = len.to_string();
        ctx.file_text.insert(
            &path,
            Some(Arc::from(format!("one\r\n{}", "x".repeat(len - 5)))),
        );
        let lines = ctx.read_lines(&path).unwrap();
        assert_eq!(lines[0], "one");
        assert_eq!(
            Arc::ptr_eq(&lines, &ctx.read_lines(&path).unwrap()),
            shared,
            "{len}"
        );
    }
}
