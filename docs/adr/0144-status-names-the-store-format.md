# 0144. `status` names the store format

- Date of the decision: 2026-12-19
- Decided by: Orc-Ting's pick (#28884), which the designer kept, adding two lines while Bob was away. Bob reviews it
  on his return.

## What changed in the spec

- **Rule 56.** The spec said `status` prints the store format on a current index and fails on a newer one. It gave
  neither the line nor the key. Now:
  - the line is `Format:  <n>`, and on an older index `Format:  <n> (this binary <m>)`, beside the older-format line;
  - in JSON the `"index"` object gives `storeFormat` (the index's) and `currentStoreFormat` (this binary's);
  - a newer index fails with `index store format <n> is newer than this binary's <m>: run ccting index to rebuild`.
- **Rule 10, `status` within 2 seconds.** When `status` gives only the index's format and state, they are two lines:
  the `Index:` line and the `Format:` line. The JSON `"index"` object gains the two keys.

## Why

- **The spec promised the format with no form.** The code printed no store format, and the newer-format refusal had no
  wording, so each lane would have had to invent one.
- **The store format decides what happens next.** An older index is deleted and rebuilt on first access, and a newer
  one is refused (rule 56). So whoever reads `status` needs both numbers.

## Choices the designer made

- **The two keys go in the `"index"` object.** `builtWithExtractionVersion` and `currentExtractionVersion` already sit
  there, and that object is what `status` gives when it reads nothing else in time. Rule 10 says that answer always
  gives the index's format.
- **JSON carries this binary's format too.** On an older index the text names it as `(this binary <m>)`, so a JSON
  reader gets the same fact from `currentStoreFormat`.
