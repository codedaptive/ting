---
name: ccting
description: Code intelligence for the current repository through Ting. Use it before reading or searching files to find a symbol's source, its callers and callees, what a change would affect, or the code relevant to a question, in one call.
---

# Ting

Ting keeps an index of a project's symbols and the calls, imports and references between them. Index a project once with `{program} init` in its root; the index then follows changes.

## MCP tools (server `ccting`)

- `explore`: the source of the symbols relevant to a question or a list of names, with the call paths between them. Start here.
- `node`: one symbol's source with its callers and callees, or a file's lines.
- `search`: find symbols by name.
- `callers`, `callees`: who calls a symbol, and what it calls.
- `impact`: what changing a symbol would reach.
- `files`, `status`: the indexed files, and the index's state.

Pass the project's root as `projectPath` on every call.

## Command line

`{program} explore "<names or question>"`, `{program} node <symbol>`, `{program} callers <symbol>`, `{program} impact <symbol>`, `{program} status`, `{program} sync`. `{program} --help` lists the public commands.

## Tokens saved

When the tokens-saved line is on, a text answer that replaces reading may open with `[ccting] saved ≈ N tokens (estimate)`. N estimates the reading the answer replaced: the files holding the symbols it shows, at characters / 4, less the answer. It is information only and asks nothing of you. `{program} stats` sums the recorded estimates.
