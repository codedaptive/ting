// codechi:test rit
use super::{append_checkpoint_footer, AnswerCheckpoint, Dirty};
use ::server_core::protocol::{ToolContent, ToolResult};
use serde_json::{json, Map, Value};

fn checkpoint() -> AnswerCheckpoint {
    AnswerCheckpoint { head: Some("4e076e80da2779acfb84086b17f6173b0df5568e".into()), dirty: Dirty::None, pending: Some(0), fresh: true, waited_ms: 0, timed_out: false, sync_error: None }
}

fn args(value: Value) -> Map<String, Value> { value.as_object().unwrap().clone() }

#[test]
fn requested_checkpoint_appends_only_to_first_text_item() {
    let input = ToolResult { content: vec![ToolContent { kind: "text".into(), text: "old".into() }, ToolContent { kind: "text".into(), text: "second".into() }], is_error: false, ..Default::default() };
    let result = append_checkpoint_footer(input, &args(json!({"checkpoint":true})), None, checkpoint);
    assert_eq!(result, ToolResult { content: vec![ToolContent { kind: "text".into(), text: "old\n\nCheckpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes".into() }, ToolContent { kind: "text".into(), text: "second".into() }], is_error: false, ..Default::default() });
}

#[test]
fn fresh_checkpoint_appends_without_checkpoint_argument_or_read() {
    let result = append_checkpoint_footer(ToolResult::text("old"), &args(json!({})), Some(checkpoint()), || panic!("must not read"));
    assert_eq!(result, ToolResult::text("old\n\nCheckpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes"));
}

#[test]
fn error_result_with_fresh_checkpoint_is_unchanged() {
    let input = ToolResult { is_error: true, ..ToolResult::text("error") };
    assert_eq!(append_checkpoint_footer(input.clone(), &args(json!({})), Some(checkpoint()), || panic!("must not read")), input);
}

fn unchanged(input: ToolResult, arguments: Value) {
    assert_eq!(append_checkpoint_footer(input.clone(), &args(arguments), None, || panic!("must not read")), input);
}

#[test]
fn error_result_does_not_read() {
    unchanged(ToolResult { is_error: true, ..ToolResult::text("error") }, json!({"checkpoint":true}));
}
#[test]
fn absent_checkpoint_does_not_read() { unchanged(ToolResult::text("old"), json!({})); }
#[test]
fn false_checkpoint_does_not_read() { unchanged(ToolResult::text("old"), json!({"checkpoint":false})); }
#[test]
fn string_checkpoint_does_not_read() { unchanged(ToolResult::text("old"), json!({"checkpoint":"true"})); }
#[test]
fn numeric_checkpoint_does_not_read() { unchanged(ToolResult::text("old"), json!({"checkpoint":1})); }
#[test]
fn fresh_alone_does_not_read() { unchanged(ToolResult::text("old"), json!({"fresh":true})); }
#[test]
fn empty_content_does_not_read() { unchanged(ToolResult { content: vec![], is_error: false, ..Default::default() }, json!({"checkpoint":true})); }
#[test]
fn non_text_first_content_does_not_read() {
    unchanged(ToolResult { content: vec![ToolContent { kind: "image".into(), text: "old".into() }], is_error: false, ..Default::default() }, json!({"checkpoint":true}));
}

#[test]
fn parity_callers_insert_entry() {
    let base = r###"**Callers of insertEntry — 2 distinct definitions (narrow with `file`)**

**OutboxStore::insertEntry** (method) — packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift:444
- insertEntry (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift:445 — calls itself
- remintAll (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift:435
- append (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift:97, 165, 170
- insertEntry (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift:451 — calls itself

**FedOutboxStore::insertEntry** (method) — packages/kits/ConvergenceKit/Sources/ConvergenceKitFederation/FedOutboxStore.swift:313
- append (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKitFederation/FedOutboxStore.swift:202, 225, 230
- insertEntry (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKitFederation/FedOutboxStore.swift:318 — calls itself
- insertEntry (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKitFederation/FedOutboxStore.swift:328 — calls itself"###;
    let expected = r###"**Callers of insertEntry — 2 distinct definitions (narrow with `file`)**

**OutboxStore::insertEntry** (method) — packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift:444
- insertEntry (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift:445 — calls itself
- remintAll (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift:435
- append (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift:97, 165, 170
- insertEntry (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift:451 — calls itself

**FedOutboxStore::insertEntry** (method) — packages/kits/ConvergenceKit/Sources/ConvergenceKitFederation/FedOutboxStore.swift:313
- append (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKitFederation/FedOutboxStore.swift:202, 225, 230
- insertEntry (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKitFederation/FedOutboxStore.swift:318 — calls itself
- insertEntry (method) - packages/kits/ConvergenceKit/Sources/ConvergenceKitFederation/FedOutboxStore.swift:328 — calls itself

Checkpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes"###;
    let result = append_checkpoint_footer(ToolResult::text(base), &args(json!({"checkpoint":true})), None, checkpoint);
    assert_eq!(result.content[0].text, expected);
}

#[test]
fn parity_impact_codex_memory_store() {
    let base = r###"**Impact: "CodexMemoryStore" affects 33 symbols**

**apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:**
CodexMemoryStore:110, secureWrite:140, save:117, saveState:130, removeState:135, loadState:122, load:111

**apps/mootx01/Sources/mootx01/Commands/EnableCommand.swift:**
enableCodexMemory:73, disableCodexMemory:337, run:53, run:319

**apps/mootx01/Tests/MootInstallerCoreTests/CodexMemoryTests.swift:**
secureState:41

**packages/kits/ConvergenceKit/Sources/ConvergenceKitCloudKit/Engine/CloudKitStateActor.swift:**
reenroll:648

**examples/MootCalendarIngest/App/CalendarIngestModel.swift:**
seedSampleCalendarEvents:213

**apps/mootx01/Sources/mootx01/Commands/CodexMemoryCommand.swift:**
run:15, run:128

**packages/kits/CorpusKit/Tests/CorpusKitTests/BasisChunkedPersistenceTests.swift:**
upgradedEstateAcceptsMultiPartWrites:485

**packages/kits/VectorKit/Sources/VectorKit/VectorStore.swift:**
_ensureIndexBuilt:1958, addPayload:551, findNearest:1248, addPayloads:724, beginDeferredIndex:940

**packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/EstateHydration.swift:**
rebuildDerivedAccelerators:193, open:101

**packages/kits/GeniusLocusKit/Tests/GeniusLocusKitTests/HydrateRoundTripTests.swift:**
vectorSidecarPersistsOnDerivedAcceleratorFlush:385, hydrateRoundTripMatrixTierEquivalence:265, rebuildPersistsSnapshotAndLoadsForward:440

**packages/kits/AriaMcpKit/Sources/AriaMCP/RecipeTools.swift:**
runDream:1582

**packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/EstateMaintenance.swift:**
rebuildAfterPhysicalRemoval:158

**apps/mootx01/Sources/mootx01/Commands/ServeCommand.swift:**
run:45

**apps/aria-mcp-server/Sources/aria-mcp/AriaMCPMain.swift:**
run:66

**packages/kits/ConvergenceKit/Sources/ConvergenceKitCloudKit/Engine/PushCycle.swift:**
push:38

**examples/MootCalendarIngest/App/ContentView.swift:**
body:23
"###;
    let expected = r###"**Impact: "CodexMemoryStore" affects 33 symbols**

**apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:**
CodexMemoryStore:110, secureWrite:140, save:117, saveState:130, removeState:135, loadState:122, load:111

**apps/mootx01/Sources/mootx01/Commands/EnableCommand.swift:**
enableCodexMemory:73, disableCodexMemory:337, run:53, run:319

**apps/mootx01/Tests/MootInstallerCoreTests/CodexMemoryTests.swift:**
secureState:41

**packages/kits/ConvergenceKit/Sources/ConvergenceKitCloudKit/Engine/CloudKitStateActor.swift:**
reenroll:648

**examples/MootCalendarIngest/App/CalendarIngestModel.swift:**
seedSampleCalendarEvents:213

**apps/mootx01/Sources/mootx01/Commands/CodexMemoryCommand.swift:**
run:15, run:128

**packages/kits/CorpusKit/Tests/CorpusKitTests/BasisChunkedPersistenceTests.swift:**
upgradedEstateAcceptsMultiPartWrites:485

**packages/kits/VectorKit/Sources/VectorKit/VectorStore.swift:**
_ensureIndexBuilt:1958, addPayload:551, findNearest:1248, addPayloads:724, beginDeferredIndex:940

**packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/EstateHydration.swift:**
rebuildDerivedAccelerators:193, open:101

**packages/kits/GeniusLocusKit/Tests/GeniusLocusKitTests/HydrateRoundTripTests.swift:**
vectorSidecarPersistsOnDerivedAcceleratorFlush:385, hydrateRoundTripMatrixTierEquivalence:265, rebuildPersistsSnapshotAndLoadsForward:440

**packages/kits/AriaMcpKit/Sources/AriaMCP/RecipeTools.swift:**
runDream:1582

**packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/EstateMaintenance.swift:**
rebuildAfterPhysicalRemoval:158

**apps/mootx01/Sources/mootx01/Commands/ServeCommand.swift:**
run:45

**apps/aria-mcp-server/Sources/aria-mcp/AriaMCPMain.swift:**
run:66

**packages/kits/ConvergenceKit/Sources/ConvergenceKitCloudKit/Engine/PushCycle.swift:**
push:38

**examples/MootCalendarIngest/App/ContentView.swift:**
body:23


Checkpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes"###;
    let result = append_checkpoint_footer(ToolResult::text(base), &args(json!({"checkpoint":true})), None, checkpoint);
    assert_eq!(result.content[0].text, expected);
}

#[test]
fn parity_node_codex_memory_store() {
    let base = r###"**CodexMemoryStore** (enum)

**Location:** apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:110

**Members (6):**

- load (method):111
- save (method):117
- loadState (method):122
- saveState (method):130
- removeState (method):135
- secureWrite (method):140

> Structural outline only. Read `apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift` or call node on a specific member for its body."###;
    let expected = r###"**CodexMemoryStore** (enum)

**Location:** apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:110

**Members (6):**

- load (method):111
- save (method):117
- loadState (method):122
- saveState (method):130
- removeState (method):135
- secureWrite (method):140

> Structural outline only. Read `apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift` or call node on a specific member for its body.

Checkpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes"###;
    let result = append_checkpoint_footer(ToolResult::text(base), &args(json!({"checkpoint":true})), None, checkpoint);
    assert_eq!(result.content[0].text, expected);
}

#[test]
fn parity_search_memory_store() {
    let base = r###"**Search Results (10 found)**

**CodexMemoryStore** (enum)
apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:110

**load** (method)
apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:111

**save** (method)
apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:117

**loadState** (method)
apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:122

**saveState** (method)
apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:130

**makeInMemoryStore** (function)
packages/kits/LocusKit/Tests/LocusKitTests/LocusKitTelemetryTests.swift:135

**InMemoryStoreWithState** (class)
packages/kits/NeuronKit/Tests/NeuronKitTests/CoRecallCountsTests.swift:32

**loadPolicy** (method)
packages/kits/NeuronKit/Tests/NeuronKitTests/CoRecallCountsTests.swift:35

**savePolicy** (method)
packages/kits/NeuronKit/Tests/NeuronKitTests/CoRecallCountsTests.swift:36

**loadBandit** (method)
packages/kits/NeuronKit/Tests/NeuronKitTests/CoRecallCountsTests.swift:37
"###;
    let expected = r###"**Search Results (10 found)**

**CodexMemoryStore** (enum)
apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:110

**load** (method)
apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:111

**save** (method)
apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:117

**loadState** (method)
apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:122

**saveState** (method)
apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift:130

**makeInMemoryStore** (function)
packages/kits/LocusKit/Tests/LocusKitTests/LocusKitTelemetryTests.swift:135

**InMemoryStoreWithState** (class)
packages/kits/NeuronKit/Tests/NeuronKitTests/CoRecallCountsTests.swift:32

**loadPolicy** (method)
packages/kits/NeuronKit/Tests/NeuronKitTests/CoRecallCountsTests.swift:35

**savePolicy** (method)
packages/kits/NeuronKit/Tests/NeuronKitTests/CoRecallCountsTests.swift:36

**loadBandit** (method)
packages/kits/NeuronKit/Tests/NeuronKitTests/CoRecallCountsTests.swift:37


Checkpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes"###;
    let result = append_checkpoint_footer(ToolResult::text(base), &args(json!({"checkpoint":true})), None, checkpoint);
    assert_eq!(result.content[0].text, expected);
}
