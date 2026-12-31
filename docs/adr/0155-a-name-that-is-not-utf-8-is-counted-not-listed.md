# 0155. A name that is not valid UTF-8 is counted, not listed

- Date of the decision: 2026-12-21
- Decided by: the designer, on Orc-Ting's question (#30681) from extract's file-source move (#30678) and store's
  note 4 (#30256), while Bob was away. Bob reviews it on his return.
- Status: for 1.2.0, in the file source (rule 11). The 1.1.x line keeps its walk.

## What changed in the spec

- **Rule 11, Where layers come from.** A folder's listing leaves out an entry whose name is not valid UTF-8, on disk
  and in a commit alike. No index or answer holds a path under a changed name. The walk counts such an entry as rule 46
  would count the same entry under a name Ting could hold, in the same place: `not-indexed` where the walk would
  have indexed it, else as that entry would count. A folder with such a name is not entered and counts once:
  `not-indexed` where the walk would have entered it, data where it would have skipped it as ignored.
- **Rule 46, `not-indexed`.** Its list names source files and folders whose name is not valid UTF-8.

## Why

- **Three answers were on the table,** and the spec already ruled out two of them.
  - **A changed name** (the old walks' lossy name, `to_string_lossy` in
    `crates/source-files/src/discover/walk/count_unheld_ignored.rs:66` at `2eba6de0dc`, as the fork's Node walk does)
    puts a path in the index that names no file. The file is listed and counted but can never be read back, so it is
    never indexed. Two such names can also become the same path.
  - **Dropping it silently** (store's `list_directory`, #30256) leaves a source file that could hold a caller out of
    the index, with nothing to say so. Rule 46 exists to report that case: "files that could hold a caller are not in
    the index", and "Only what the index tried and failed to index counts".
  - **Counting it** is what rule 46 already asks. The index tried and failed to hold the file, so an answer that might
    miss a caller there says `not-indexed`, and a file that holds no code counts as data.

## Choices the designer made

- **As the same entry would count under a name Ting could hold** (made plain the same day, Coord-extract #30986, on
  five places Kong's check of extract-1-2-file-source-4 found where "by its extension" and the walk's own tally
  differ). The entry is judged in its own place by the same walk: one the walk would have indexed counts as
  `not-indexed`, since the index tried and failed to hold it; one passed over or skipped counts as rule 46 counts that
  entry. So a file in an ignored folder counts as ignored data (rule 46, "Only what the index tried and failed to
  index counts"); "source" is rule 46's (a Linguist `programming` extension, or a file Ting parses, a theme's JSON
  template in `templates/` included); a name with no extension or only a leading dot, passed over for its extension,
  counts nothing, as the tally leaves it out, but counts as ignored data where the walk would have skipped it as
  ignored (Coord-extract #31008: "nothing" holds only where the tally counts nothing); and a fifo or a socket counts
  nothing, as the walk counts no entry that is neither a file nor a folder. A file that holds no code counts as data,
  which never makes an answer incomplete.
- **A folder is counted once and not entered.** A listing that leaves its name out cannot name its children. Where the
  walk would have entered it, it may hold source files, so it counts as `not-indexed`; where the walk would have
  skipped it as ignored, it counts as data. Inside an ignored folder the walk opens only because an included path
  leads through it (#31008), it counts as `not-indexed` when an include pattern can match a path beneath it, and as
  data otherwise (#31021, a Kong sev 1 on the first wording, "when included content would have led the walk into
  it", since no walk sees inside such a folder). With `gen/` ignored, `include gen/**` makes it `not-indexed`;
  `include gen/*.rs` leaves it data.
- **Patterns match the lossy name, for matching only** (Coord-extract #31021, a Kong sev 2). Judging an entry as its
  named twin needs the ignore and include patterns that read a name's stem (`cmake-build-*/`, `bazel-*/`), not only
  its extension. The name with each invalid UTF-8 byte sequence replaced by one U+FFFD (Orc-Ting #31028: Rust's
  `to_string_lossy` and the fork's Node decoder both do so, so bytes FF FE give two, which matters only to `?` and
  class patterns) is the nearest name a pattern can be matched against, and it answers stem patterns as the twin
  would. It is never held, listed or shown, so no index or
  answer holds a changed name.
- **The 1.1.x line keeps its walk.** It takes bug fixes only, and this case blocks nothing there. That means the
  release line. Develop's walks are 1.2's, the main walk of a folder git does not list included
  (`scan_directory_walk.rs:84-111` at `2eba6de0dc`), so every walk counts such names (Coord-extract #30929, a Kong
  sev 1 on extract-1-2-file-source-3).
- **A link counts as what the walk takes it for** (added the same day, Coord-extract #30929). The walk of a folder
  git does not list follows links, each real folder once, and skips a broken one (`scan_directory_walk.rs:43-46`,
  `:113-117`; the fork's `scanDirectoryWalk`). There a link to a folder with an unreadable name is a folder the walk
  would have entered, so it counts once as `not-indexed`; a link to a file counts as that file; a broken one counts
  nothing. On the disk the entry's raw path can still be followed. Git's listing and a commit never descend through a
  link (designer #30188), so there a link counts by its own name, as a file of that name would count.
- **A link the walk cannot follow counts nothing** (Coord-extract #31008, replacing the same day's first answer). The
  first answer counted it as `not-indexed`, the answer that may say too much. But the walk skips a named link it
  cannot follow, broken or not (`scan_directory_walk.rs:115-117`), so that answer counted an unreadable one where its
  named twin counts nothing, against the rule above.

## What is left

- The code, with the 1.2 file-source move: extract's helper and store's `list_directory` report such entries for the
  count, not as names.
