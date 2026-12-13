//! The PARITY_REPORT markdown for a small comparison outcome, exactly: the header with the date, the Tessera commit
//! and the corpus commit when there is one; the per-tool table; each judged difference with its kind, unresolved tag,
//! first differing line, both differing lines and the first 3 lines of each answer; the better and the reported
//! lists with their reasons; then the skipped list.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;
use crate::parity_outcome::ParityOutcome;
use crate::render_parity_report::render_parity_report;

fn outcome() -> ParityOutcome {
    let mut left = AnswerSet::new();
    let mut right = AnswerSet::new();
    left.insert(AnswerKey::new("callers", "a"), "x\ny\nz\nw\n".into());
    right.insert(AnswerKey::new("callers", "a"), "x\n".into());
    left.insert(AnswerKey::new("callers", "b"), "same\n".into());
    right.insert(AnswerKey::new("callers", "b"), "same\n".into());
    left.insert(AnswerKey::new("node", "n"), "n\n".into());
    for (tool, query, l, r) in [("callers", "c", "c1\n", "c2\n"), ("status", "text", "l\n", "r\n"), ("search", "s", "s1\n", "s2\n")] {
        left.insert(AnswerKey::new(tool, query), l.into());
        right.insert(AnswerKey::new(tool, query), r.into());
    }
    let differs = |tool: &str, query: &str| Difference::Differs {
        key: AnswerKey::new(tool, query), line: 1, left: String::new(), right: String::new(),
    };
    ParityOutcome {
        left,
        right,
        differences: vec![(
            Difference::Differs {
                key: AnswerKey::new("callers", "a"),
                line: 2,
                left: "y".into(),
                right: String::new(),
            },
            Some("unresolved (unresolved references)"),
        )],
        known: Vec::new(),
        better: vec![(differs("search", "s"), "better: correct s1".into())],
        reported: vec![
            (differs("callers", "c"), "same callers entries".into()),
            (differs("status", "text"), "not a core answer".into()),
        ],
        cli: Vec::new(),
        skipped: vec![(AnswerKey::new("node", "n"), "not served: --fresh".into())],
    }
}

const REPORT: &str = "# Parity report 2026-11-04

Tessera commit: 7e5457a
Corpus commit: c0ffee1

## Per tool

| tool | compared | equal | different | known | better | reported | skipped | unresolved |
|---|---|---|---|---|---|---|---|---|
| callers | 3 | 1 | 1 | 0 | 0 | 1 | 0 | 1 |
| node | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 |
| search | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 |
| status | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 0 |

## Judged differences (1)

### callers/a DIFFERS line 2 [unresolved (unresolved references)]

- left:  \"y\"
- right: \"\"

Left, first 3 lines:

```
x
y
z
```

Right, first 3 lines:

```
x
```

## Better (1)

- search/s: better: correct s1

## Reported, not judged (2)

- callers/c: same callers entries
- status/text: not a core answer

## Skipped (1)

- node/n: not served: --fresh
";

fn render_parity_report_writes_the_exact_markdown_for_a_small_case() {
    assert_eq!(
        render_parity_report(&outcome(), "2026-11-04", "7e5457a", Some("c0ffee1")),
        REPORT
    );
}

fn render_parity_report_places_the_cli_section_after_the_table() {
    let mut o = outcome();
    o.cli = vec![AnswerKey::new("callers", "a"), AnswerKey::new("callers", "b")];
    let got = render_parity_report(&o, "2026-11-04", "7e5457a", Some("c0ffee1"));
    assert!(got.contains("| status | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 0 |\n\n## CLI to CLI (2)\n\n- callers/a\n- callers/b\n\n## Judged differences (1)\n"), "{got}");
}

fn render_parity_report_marks_a_tagged_cli_difference_after_the_key() {
    let mut o = outcome();
    o.cli = vec![AnswerKey::new("callers", "a")];
    let got = render_parity_report(&o, "2026-11-04", "7e5457a", None);
    assert!(got.contains("\n### callers/a (cli) DIFFERS line 2 [unresolved (unresolved references)]\n"), "{got}");
}

fn render_parity_report_marks_an_untagged_cli_difference_after_the_key() {
    let mut o = outcome();
    o.cli = vec![AnswerKey::new("callers", "a")];
    o.differences[0].1 = None;
    let got = render_parity_report(&o, "2026-11-04", "7e5457a", None);
    assert!(got.contains("\n### callers/a (cli) DIFFERS line 2\n"), "{got}");
}

fn render_parity_report_without_a_corpus_commit_leaves_its_line_out() {
    let got = render_parity_report(&outcome(), "2026-11-04", "unknown", None);
    assert!(
        got.starts_with("# Parity report 2026-11-04\n\nTessera commit: unknown\n\n## Per tool\n"),
        "{got}"
    );
}

fn render_parity_report_heads_an_untagged_difference_without_a_tag() {
    let mut o = outcome();
    o.differences[0].1 = None;
    let got = render_parity_report(&o, "2026-11-04", "7e5457a", None);
    assert!(
        got.contains("\n### callers/a DIFFERS line 2\n"),
        "no untagged heading in: {got}"
    );
    assert!(!got.contains("unresolved ("), "{got}");
}

case_table! {
    render_parity_report_writes_the_exact_markdown_for_a_small_case,
    render_parity_report_places_the_cli_section_after_the_table,
    render_parity_report_marks_a_tagged_cli_difference_after_the_key,
    render_parity_report_marks_an_untagged_cli_difference_after_the_key,
    render_parity_report_without_a_corpus_commit_leaves_its_line_out,
    render_parity_report_heads_an_untagged_difference_without_a_tag,
}
