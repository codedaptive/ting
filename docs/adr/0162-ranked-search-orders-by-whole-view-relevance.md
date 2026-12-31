# 0162. A ranked search orders by whole-view relevance; layer order is for unscored rows only

- Date of the decision: 2026-12-26
- Decided by: Bob, through creator (#39658: "ranked search uses whole-view relevance equal to a flat index, ties by
  answer key. Bottom-up layer order only for unscored listings."). The designer drafted the text.
- Status: **Accepted.**

## What changed in the spec

- **Rule 11, layered search (SPEC :135).** A ranked search orders its rows by whole-view relevance, which equals what
  a flat index of the same tree would give, and rows of equal relevance by answer key. Bottom-up layer order applies
  only to rows with no score, such as a listing.

## Why

The old text scored every hit against the whole view and then ordered rows layer by layer from the bottom, which
threw the score away. In a folder stacked over main, a search for `parse` found main's `parse_config_defaults`
(score 2.1) and the folder's own edited `fn parse` (score 9.4). Layer order listed the weak hit first; a flat index of
the same files lists `parse` first. A stacked folder now ranks as a flat index would (designer, creator #39524, #39542;
Orc-Ting #39247 had already built to it).
