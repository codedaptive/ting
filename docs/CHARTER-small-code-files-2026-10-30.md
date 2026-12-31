# Charter: small code files

Bob, 2026-10-30. For Ting and all new code written alongside it.

## Why

We aim for Small Code Files (Recommended):

1. Better Context Focus: Smaller files fit cleanly into an agent's context window without hitting truncation or token budget caps
2. Fewer Hallucinations & Mistakes: Agents are less likely to modify the wrong function, forget existing code, or break hidden dependencies when the entire file scope is visible in a single read pass.
3. Easier Recovery: If an agent makes a mistake, reading a small file top-to-bottom lets it re-evaluate and fix the code on a retry attempt rather than losing track of details midway.
4. Clearer Architecture: Focused files with single responsibilities allow tools to pinpoint bugs and test rules much more accurately

We avoid Large Code Files (Problematic):

1. Skimming Instead of Reading: Most agent tools cap single-pass file reads (e.g., Claude Code caps out around 2,000 lines by default). For a 5,000-line file, the agent has to skim, grep, or read chunks—missing context buried in the middle.
2. Attention Degradation: Even when an LLM pulls a massive file into its context window, model attention drops significantly for details sitting right in the middle of long inputs (the "lost-in-the-middle" problem).
3. High Token Cost & Bloat: Agentic loops replay the entire growing conversation transcript and tool outputs on every single turn. Large files multiply token consumption and run up bills fast.
4. Over engineering Tendency: When handed a simple task inside a sprawling, messy context, agents often overcomplicate things—spawning unnecessary abstractions, extra helper files, or bloated dependencies

## How

### Scope
- Applies to all new code.
- Moot code is used as it is at first.
- The vendored upstream CodeGraph parsing kernel stays as upstream wrote it.

### One public symbol per file
- A file holds exactly one public function, type or trait, plus private helpers that nothing else uses.
- A type's methods each get their own file: one `impl` block per file in Rust, one extension per file in Swift.
- The file is named after its symbol.

### Size limit
- **One objective per file:** a source file does one discrete thing, small enough that updating or maintaining it fits in one context read.
- About **150 lines of code** is the rough ceiling, not a gate: comments and blank lines don't count, the count is taken after default rustfmt, and one statement wrapped over several lines counts as one. Test files and test-support fixtures don't count.
- Packing code onto long lines does not meet it; the reviewer judges the objective, not the count.
- No build or push gate counts lines.
- When a file holds more than one objective or runs well past the ceiling, the zone lead decides how to split it.
- An older file past the ceiling is split when it is next changed.
- **Exceptions:** the zone lead may approve a file past the ceiling. The file's header comment says why.

### Where a function lives
- A function lives at the lowest level that covers all its callers:
  - **kit-internal:** used only inside one kit;
  - **product-shared:** used by several kits in one product;
  - **platform-shared:** used across products.
- When a second kit needs a function, it moves up a level instead of being copied.
- The orchestrator approves every promotion into shared code.

### Centralizing
- Identical behaviour is centralized.
- Similar functions stay separate until they converge.

### Naming (Rust)
- The file is named after its symbol in snake_case (`open_database.rs`). Folders follow the module path.
- Each folder's `mod.rs` is its bridge: it declares the folder's files and `pub use`s the public symbols. Each crate's `lib.rs` is its bridge.
- The Swift convention is set when the Swift port starts.

### Tests
- Each source file has a sibling test file (`open_database_tests.rs`), declared test-only in `mod.rs`.
  - A file with no logic (a type with derived traits, a constant) needs none (Bob, 2026-12-20, through Director-Ting
    #30306: "YES, exempt logic-free files from sibling tests").
- Tests of how pieces work together go in the crate's `tests/` folder, against the public surface.

### Signs it's working
- Compare small-file code with moot code used as it is, on:
  - tests passing on the first try;
  - tokens per task;
  - merge conflicts between lanes;
  - how much review sends back.
- Judged after Ting's first version.
