//! `pascal_headers`: a Pascal file's routine headers and the lines where its unit's code resumes.

use std::rc::Rc;
use std::sync::OnceLock;

use resolve_base_model::context::{file_lines, ResolutionContext};
use regex::Regex;

use crate::strip_generic_args::strip_generic_args;
use resolve_pascal_outline::{PascalMemo, RoutineHeader};

fn header_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^(?:class\s+)?(?:procedure|function|constructor|destructor|operator)\s+([A-Za-z_][\w.<>, ]*?)\s*[(:;]")
            .expect("literal regex")
    })
}

fn resume_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)^(?:end;|(?:initialization|finalization)\b)").expect("literal regex"))
}

/// The file's header lines in order (the fork's `headerClassAt` index, pascal-scope.ts:297-319): a line at column 0
/// that is `end;`, `initialization` or `finalization` resumes the unit's code; one that declares a routine
/// (`procedure TFoo.Bar;`, `class function TList<T>.Make: T;`) is a routine header, with the class its dotted name
/// qualifies, generic parameters and spaces dropped, its parts joined by `::`. Only lines starting with one of
/// c, d, e, f, i, o, p (either case) are matched.
pub fn pascal_headers(path: &str, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Rc<[RoutineHeader]> {
    let hit = memo.headers.borrow().get(path).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let lines = file_lines(ctx, path).unwrap_or_default();
    let mut headers = Vec::new();
    for (line, text) in (1u32..).zip(lines.iter()) {
        if !text.bytes().next().is_some_and(|b| b"cdefiop".contains(&(b | 0x20))) {
            continue;
        }
        if resume_re().is_match(text) {
            headers.push(RoutineHeader { line, class_qn: None, routine: false });
            continue;
        }
        let Some(written) = header_re().captures(text) else {
            continue;
        };
        let name: String = strip_generic_args(&written[1]).split_whitespace().collect();
        let class_qn = name.rsplit_once('.').map(|(class, _)| class.replace('.', "::"));
        headers.push(RoutineHeader { line, class_qn, routine: true });
    }
    let headers: Rc<[RoutineHeader]> = headers.into();
    memo.headers.borrow_mut().insert(path.to_string(), Rc::clone(&headers));
    headers
}
