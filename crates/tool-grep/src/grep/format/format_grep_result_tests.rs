// codechi:test rit
use super::format_grep_result::format_grep_result;
use crate::grep::result::GrepGroup;
use crate::grep::result::GrepHit;
use crate::grep::result::GrepResult;
use crate::grep::result::GrepSymbolRef;
use ::tool_support::text_search::GrepTruncated;
use shared::PROGRAM_NAME;

pub(super) fn result(
    pattern: &str,
    searched: usize,
    groups: Vec<GrepGroup>,
    strict: bool,
) -> GrepResult {
    GrepResult {
        pattern: pattern.into(),
        files_searched: searched,
        total_hits: groups.iter().map(|g| g.hits.len()).sum(),
        groups,
        truncated: GrepTruncated { files: 0, hits: 0 },
        saved: None,
        strict,
    }
}
pub(super) fn group(
    path: &str,
    name: &str,
    span: &str,
    degree: usize,
    hits: &[(u32, &str)],
) -> GrepGroup {
    GrepGroup {
        symbol: Some(GrepSymbolRef {
            id: format!("{path}#{name}"),
            name: name.into(),
            kind: "method".into(),
            path: path.into(),
            span: span.into(),
        }),
        path: path.into(),
        in_degree: degree,
        hits: hits
            .iter()
            .map(|(line, text)| GrepHit {
                line: *line,
                text: (*text).into(),
                cut_surrogate: None,
            })
            .collect(),
        questionable_in_degree: None,
        stale: false,
    }
}
pub(super) fn codex() -> GrepResult {
    let path = "apps/mootx01/Sources/mootx01/Commands/EnableCommand.swift";
    result(
        "CodexMemoryStore",
        103,
        vec![group(
            path,
            "EnableCommand.enableCodexMemory",
            "L73-L153",
            1,
            &[
                (
                    89,
                    "let previous = CodexMemoryStore.load(homeDirectory: home)",
                ),
                (
                    144,
                    "try CodexMemoryStore.save(configuration, homeDirectory: home)",
                ),
            ],
        )],
        false,
    )
}
#[test]
fn codex_memory_store_fork_golden_prefix() {
    let mut r = codex();
    let command = "apps/mootx01/Sources/mootx01/Commands/EnableCommand.swift";
    let core = "apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift";
    let hooks = "apps/mootx01/Sources/mootx01/Commands/CodexMemoryCommand.swift";
    let tests = "apps/mootx01/Tests/MootInstallerCoreTests/CodexMemoryTests.swift";
    r.groups.push(group(command, "DisableCommand.disableCodexMemory", "L337-L357", 1, &[(340, "guard var feature = CodexMemoryStore.load(homeDirectory: home), feature.enabled else {"), (355, "try CodexMemoryStore.save(feature, homeDirectory: home)")]));
    let mut enumeration = group(
        core,
        "CodexMemoryStore",
        "L110-L150",
        0,
        &[(110, "public enum CodexMemoryStore {")],
    );
    enumeration.symbol.as_mut().unwrap().kind = "enum".into();
    r.groups.push(enumeration);
    r.groups.push(group(
        hooks,
        "CodexHookCommand.run",
        "L15-L101",
        0,
        &[
            (
                22,
                "var state = CodexMemoryStore.loadState(sessionID: sessionID, homeDirectory: home)",
            ),
            (
                28,
                "try? CodexMemoryStore.saveState(state, sessionID: sessionID, homeDirectory: home)",
            ),
            (
                37,
                "try? CodexMemoryStore.saveState(state, sessionID: sessionID, homeDirectory: home)",
            ),
            (
                41,
                "try? CodexMemoryStore.saveState(state, sessionID: sessionID, homeDirectory: home)",
            ),
            (
                54,
                "try? CodexMemoryStore.saveState(state, sessionID: sessionID, homeDirectory: home)",
            ),
            (
                63,
                "try? CodexMemoryStore.saveState(state, sessionID: sessionID, homeDirectory: home)",
            ),
            (
                64,
                "guard let config = CodexMemoryStore.load(homeDirectory: home),",
            ),
            (
                88,
                "try? CodexMemoryStore.saveState(state, sessionID: sessionID, homeDirectory: home)",
            ),
            (
                96,
                "CodexMemoryStore.removeState(sessionID: sessionID, homeDirectory: home)",
            ),
        ],
    ));
    r.groups.push(group(
        hooks,
        "CodexMemoryDoctorCommand.run",
        "L128-L190",
        0,
        &[(
            133,
            "let feature = CodexMemoryStore.load(homeDirectory: home)",
        )],
    ));
    r.groups.push(group(tests, "CodexMemoryTests.secureState", "L41-L57", 0, &[(45, "try CodexMemoryStore.save(CodexMemoryConfiguration(), homeDirectory: home)"), (48, "try CodexMemoryStore.saveState(state, sessionID: \"thread/unsafe\", homeDirectory: home)"), (49, "#expect(CodexMemoryStore.load(homeDirectory: home)?.mode == .augment)"), (50, "#expect(CodexMemoryStore.loadState(sessionID: \"thread/unsafe\", homeDirectory: home).observedMOOTWrite)"), (55, "CodexMemoryStore.removeState(sessionID: \"thread/unsafe\", homeDirectory: home)")]));
    r.total_hits = 20;
    let golden = include_str!("../../../../tessera/tests/parity/golden/fork/grep/codex-memory-store.txt");
    assert_eq!(
        format!("{}--- exit 0 ---\n", format_grep_result(&r)),
        golden
    );
}
#[test]
fn strict_insert_entry_fork_golden_prefix() {
    let path = "packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift";
    let fed = "packages/kits/ConvergenceKit/Sources/ConvergenceKitFederation/FedOutboxStore.swift";
    let mut outbox = group(
        path,
        "OutboxStore",
        "L38-L530",
        0,
        &[
            (
                441,
                "// insertEntry is internal (not private) so remintAll and future within-module",
            ),
            (
                448,
                "/// Transactional variant of `insertEntry(_:to:)`. See `append(entry:to",
            ),
        ],
    );
    outbox.symbol.as_mut().unwrap().kind = "enum".into();
    let mut federation = group(
        fed,
        "FedOutboxStore",
        "L129-L375",
        0,
        &[(
            321,
            "/// Transactional variant of `insertEntry(_:to:table:)`. See `append(entry:to",
        )],
    );
    federation.symbol.as_mut().unwrap().kind = "enum".into();
    let r = result("insertEntry", 1808, vec![
        group(path, "OutboxStore.remintAll", "L396-L437", 5, &[(435, "try await insertEntry(reminted, to: storage)")]),
        group(path, "OutboxStore.insertEntry", "L444-L446", 5, &[(444, "static func insertEntry(_ entry: OutboxEntry, to storage: any Storage) async throws {"), (445, "try await insertEntry(entry, to: storage.rowStore)")]),
        group(fed, "FedOutboxStore.insertEntry", "L313-L319", 4, &[(313, "static func insertEntry("), (318, "try await insertEntry(entry, to: storage.rowStore, table: table)")]),
        group(path, "OutboxStore.insertEntry", "L450-L452", 1, &[(450, "static func insertEntry(_ entry: OutboxEntry, to transaction: any StorageTransaction) async throws {"), (451, "try await insertEntry(entry, to: transaction.rowStore)")]),
        group(fed, "FedOutboxStore.append", "L176-L231", 1, &[(202, "try await insertEntry(entry, to: rowStore, table: table)"), (225, "try await insertEntry(entry, to: rowStore, table: table)"), (230, "try await insertEntry(entry, to: rowStore, table: table)")]),
        group(fed, "FedOutboxStore.insertEntry", "L323-L329", 1, &[(323, "static func insertEntry("), (328, "try await insertEntry(entry, to: transaction.rowStore, table: table)")]),
        group(path, "OutboxStore.append", "L76-L171", 0, &[(97, "try await insertEntry(entry, to: rowStore)"), (165, "try await insertEntry(entryToInsert, to: rowStore)"), (170, "try await insertEntry(entry, to: rowStore)")]),
        outbox,
        group(path, "OutboxStore.insertEntry", "L460-L482", 0, &[(460, "private static func insertEntry(_ entry: OutboxEntry, to rowStore: any RowStore) async throws {")]),
        federation,
        group(fed, "FedOutboxStore.insertEntry", "L338-L354", 0, &[(338, "private static func insertEntry(")]),
    ], true);
    let golden = include_str!("../../../../tessera/tests/parity/golden/fork/grep/insert-entry-strict.txt");
    assert_eq!(
        format!("{}--- exit 0 ---\n", format_grep_result(&r)),
        golden
    );
}
#[test]
fn cut_surrogate_is_replaced_on_the_text_line() {
    let mut g = group("a", "f", "L1-L1", 0, &[(1, "prefix")]);
    g.hits[0].cut_surrogate = Some(0xd83d);
    let rendered = format_grep_result(&result("x", 1, vec![g], false));
    assert!(rendered.ends_with("  L1: prefix�\n"), "{rendered}");
}

#[test]
fn truncation_module_stale_and_questionable_headers() {
    let mut symbol = group("a", "f", "L1-L2", 3, &[(1, "one")]);
    symbol.questionable_in_degree = Some(2);
    let module = GrepGroup {
        symbol: None,
        path: "a".into(),
        in_degree: 0,
        hits: vec![GrepHit {
            line: 3,
            text: "module".into(),
            cut_surrogate: None,
        }],
        questionable_in_degree: None,
        stale: false,
    };
    let stale = GrepGroup {
        symbol: None,
        path: "b".into(),
        in_degree: 0,
        hits: vec![GrepHit {
            line: 4,
            text: "changed".into(),
            cut_surrogate: None,
        }],
        questionable_in_degree: None,
        stale: true,
    };
    let mut r = result("x", 4, vec![symbol, module, stale], true);
    r.truncated = GrepTruncated { files: 1, hits: 2 };
    assert_eq!(format_grep_result(&r), format!("\"x\" — 3 hits in 3 symbols across 2 files (searched 4 indexed files)\n(truncated: 2 more hits beyond the cap, 1 indexed file unreadable — narrow with --in or refine the pattern)\n\nf · method · a:L1-L2 · 3 in-edges (2 questionable)\n  L1: one\n\na (module level) · 0 in-edges\n  L3: module\n\nb (changed since indexed, not attributed; run {PROGRAM_NAME} sync)\n  L4: changed\n"));
    r.truncated = GrepTruncated { files: 2, hits: 1 };
    assert!(format_grep_result(&r).contains("(truncated: 1 more hit beyond the cap, 2 indexed files unreadable — narrow with --in or refine the pattern)"));
}
