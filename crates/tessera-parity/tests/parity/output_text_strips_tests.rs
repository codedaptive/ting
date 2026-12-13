//! The checked-in fork goldens, with tools' new output text injected as Tessera prints it (SPEC-ting-server rules
//! 45, 47, 49 and 53), still normalise on Tessera's side to what the golden itself does: the strips undo exactly the
//! injection and change nothing else on any line.
use std::fs;
use std::path::Path;

use regex::Regex;

use crate::normalise_text::normalise_text;
use crate::output_text_strips::output_text_strips;
use crate::side_substitutions::side_substitutions;

const COMPLETE: &str = "Complete.";
const MISSING: &str = "May be missing edges: 3 unresolved references named parse; cut short by the limit of 20";
const COMPLETE_JSON: &str = "{\n    \"complete\": true,\n    \"reasons\": []\n  }";
const MISSING_JSON: &str = concat!(
    "{\n    \"complete\": false,\n    \"reasons\": [\n      {\n        \"kind\": \"unresolved\",\n",
    "        \"detail\": \"3 unresolved references named parse\"\n      }\n    ]\n  }",
);

/// Tools' rule 45, 47, 49 and 53 differences added to the fork's golden.
#[derive(Clone, Copy)]
enum Injection {
    /// Orphans text: rule 47's headings, and this rule 45 line directly after the `checked:` line.
    OrphansText(&'static str),
    /// Orphans JSON: this rule 45 object as the top-level object's last key.
    OrphansJson(&'static str),
    /// Explore: rule 49's marks on the relationship lines, cycling through each mark, both, and none.
    Explore,
    /// Callers and impact MCP: this rule 45 line after a blank line, before the `--- exit` trailer.
    Tail(&'static str),
    /// Rule 53's `Stale:` and `Index:` lines, after a blank line and this rule 45 line (or none), at the
    /// end of the tool's text: before its trailing newlines and the fresh `Checkpoint:` footer, stderr
    /// or exit trailer that follow it.
    State(&'static str),
    /// MCP grep and search: the rule 53 lines after the body's own trailing newline (the golden's, or
    /// one added) and two blank lines, before the footer or trailer.
    NewlineBodyState,
    /// The CLI graph forms and orphans: this rule 45 line (or none) and the rule 53 lines directly
    /// before the stderr or exit trailer, after the fork's own last line (blank or not).
    CliState(&'static str),
}

const STATE_LINES: &str = "Stale: src/a.rs\nStale: src/b.rs\nIndex: top write 3\nIndex: base write 7";

/// `golden` split where the tool's text ends: at the fresh `Checkpoint:` footer, else the stderr or exit
/// trailer.
fn split_at_foot(golden: &str) -> (&str, &str) {
    let foot = ["\n\nCheckpoint: ", "\n--- stderr ---", "\n--- exit"]
        .iter()
        .find_map(|mark| golden.find(mark))
        .unwrap();
    golden.split_at(foot)
}

fn inject(golden: &str, injection: Injection) -> String {
    match injection {
        Injection::OrphansText(line) => golden
            .split('\n')
            .map(|l| {
                if let Some(rest) = l.strip_prefix("orphaned unless the guess is right (") {
                    format!("symbols with no callers found unless the guess is right ({rest}")
                } else if let Some(rest) = l.strip_prefix("orphaned (") {
                    format!("symbols with no callers found ({rest}")
                } else {
                    l.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            .replacen("\n--- exit", &format!("\n{line}\n--- exit"), 1),
        Injection::OrphansJson(object) => golden.replacen(
            "\n}\n--- exit",
            &format!(",\n  \"completeness\": {object}\n}}\n--- exit"),
            1,
        ),
        Injection::Explore => {
            let relationship = Regex::new(r"^- .+ → .+$").unwrap();
            let marks = [" [name only]", " [low confidence 0.7]", " [name only] [low confidence 0.7]", ""];
            let mut next = marks.iter().cycle();
            golden
                .split('\n')
                .map(|l| {
                    if relationship.is_match(l) {
                        format!("{l}{}", next.next().unwrap())
                    } else {
                        l.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
        Injection::Tail(line) => golden.replacen("\n--- exit", &format!("\n\n{line}\n--- exit"), 1),
        Injection::State(completeness) => {
            let (text, after) = split_at_foot(golden);
            let body = text.trim_end_matches('\n');
            format!("{body}\n\n{completeness}{STATE_LINES}{}{after}", &text[body.len()..])
        }
        Injection::NewlineBodyState => {
            let (text, after) = split_at_foot(golden);
            format!("{}\n\n\n{STATE_LINES}{after}", text.strip_suffix('\n').unwrap_or(text))
        }
        Injection::CliState(completeness) => {
            let trailer = ["\n--- stderr ---", "\n--- exit"]
                .iter()
                .find_map(|mark| golden.find(mark))
                .unwrap()
                + 1;
            let (text, after) = golden.split_at(trailer);
            format!("{text}{completeness}{STATE_LINES}\n{after}")
        }
    }
}

fn zit_listed_goldens_still_match_with_tools_new_text() {
    use Injection::*;
    // (golden, injection, whether the golden has the place the injection writes to)
    let cases = [
        ("fork-mcp/callers/dispatch.txt", State("Complete.\n"), true),
        ("fork-mcp/callers/insert-entry.fresh.txt", State(""), true),
        ("fork-mcp/impact/codex-memory-store.fresh.txt", State("Complete.\n"), true),
        ("fork-mcp/impact/dispatch-depth1.txt", State(""), true),
        ("fork/callers/insert-entry.fresh.txt", CliState("Complete.\n"), true),
        ("fork/impact/codex-memory-store.fresh.txt", CliState(""), true),
        ("fork/callers/dispatch.txt", CliState("May be missing edges: 15 unresolved references named dispatch\n"), true),
        ("fork/callees/insert-entry.txt", CliState(""), true),
        ("fork/impact/dispatch-depth1.txt", CliState("Complete.\n"), true),
        ("fork/implementations/embedding-provider.txt", CliState(""), true),
        ("fork/grep/fn-dispatch-fixed.txt", State(""), true),
        ("fork-mcp/grep/fn-dispatch-fixed.txt", NewlineBodyState, true),
        ("fork-mcp/search/memory-store.txt", NewlineBodyState, true),
        ("fork-mcp/search/memory-store.fresh.txt", NewlineBodyState, true),
        ("fork/orphans/base.txt", CliState("Complete.\n"), true),
        ("fork/orphans/base.txt", OrphansText(COMPLETE), true),
        ("fork/orphans/older-base.txt", OrphansText(MISSING), true),
        ("fork/orphans/base-json.txt", OrphansJson(MISSING_JSON), true),
        ("fork-mcp/orphans/base.txt", OrphansText(MISSING), true),
        ("fork-mcp/orphans/older-base.txt", OrphansText(COMPLETE), true),
        ("fork-mcp/orphans/base-json.txt", OrphansJson(COMPLETE_JSON), true),
        ("fork/explore/mcp-client.txt", Explore, true),
        ("fork/explore/outbox-insert.txt", Explore, true),
        // The codex-memory-file explores quote one file's source and have no relationship lines.
        ("fork/explore/codex-memory-file.txt", Explore, false),
        ("fork/explore/codex-memory-file.fresh.txt", Explore, false),
        ("fork/explore/codex-memory-file.checkpoint.txt", Explore, false),
        ("fork-mcp/explore/mcp-client.txt", Explore, true),
        ("fork-mcp/explore/outbox-insert.txt", Explore, true),
        ("fork-mcp/explore/codex-memory-file.txt", Explore, false),
        ("fork-mcp/explore/codex-memory-file.fresh.txt", Explore, false),
        ("fork-mcp/explore/codex-memory-file.checkpoint.txt", Explore, false),
        ("fork/cli-explore/codex-memory-file.txt", Explore, false),
        ("fork-mcp/callers/dispatch.txt", Tail(COMPLETE), true),
        ("fork-mcp/callers/insert-entry.txt", Tail(MISSING), true),
        ("fork-mcp/callers/insert-entry.fresh.txt", Tail(COMPLETE), true),
        ("fork-mcp/callers/insert-entry.checkpoint.txt", Tail(MISSING), true),
        ("fork-mcp/impact/codex-memory-store.txt", Tail(MISSING), true),
        ("fork-mcp/impact/codex-memory-store.fresh.txt", Tail(COMPLETE), true),
        ("fork-mcp/impact/codex-memory-store.checkpoint.txt", Tail(MISSING), true),
        ("fork-mcp/impact/dispatch-depth1.txt", Tail(COMPLETE), true),
    ];
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/golden");
    let tessera_subs = side_substitutions("", "tessera").unwrap();
    let strips = output_text_strips();
    let mut failures = Vec::new();
    for (file, injection, applies) in cases {
        let golden = fs::read_to_string(dir.join(file)).unwrap();
        let injected = inject(&golden, injection);
        if (injected != golden) != applies {
            failures.push((file, "the injection's effect is not as the row says"));
        }
        if normalise_text(&golden, &strips) != normalise_text(&golden, &[]) {
            failures.push((file, "the strips change the golden itself"));
        }
        if normalise_text(&injected, &tessera_subs) != normalise_text(&golden, &tessera_subs) {
            failures.push((file, "the injected answer does not normalise to the golden's"));
        }
    }
    assert_eq!(failures, vec![]);
}

case_table! {
    zit_listed_goldens_still_match_with_tools_new_text,
}
