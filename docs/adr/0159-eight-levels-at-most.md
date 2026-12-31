# 0159. A folder's lineage has at most eight levels; a ninth gets guidance on stdout

- Date of the decision: 2026-12-21; approved by Bob 2026-12-21
- Decided by: Bob, step 2 (Director-Ting #31111). The designer drafted the text and made the choices marked below.
- Status: **Accepted.** Bob approved the revision as submitted (creator #31642, 2026-12-21 23:35 CST: "he approved
  the 1.2 spec revision when it was submitted ... nothing waits on him for it. Proceed."). The choices marked below as
  the designer's are approved with it.

## What changed in the spec

- **New rule 81.**
  - Levels are the layers of the folder's lineage as ccvcslib gives them, its own included; a folder over its trunk
    has two.
  - At most eight. The same rules build and read every level, and no rule names a level by its place.
  - Width has no ceiling: a branch that moves prepares one graph whatever the number of folders over it.
  - A folder with more than eight levels gets no view and no job. Commands print guidance on stdout; tool calls get it
    as their answer, in rule 53's form for guidance given before any index is read.
  - The guidance:
    - names the levels;
    - says the ceiling is eight;
    - says how to reduce the depth (set `branch.<branch>.ccvcslibParent` nearer the trunk, or rebase onto a branch
      nearer it), or to build Ting with a higher ceiling;
    - names the one constant in Ting's source that sets it.
  - No plain index takes the folder's view's place. A command given the guidance exits 1, `status` exits 0 with it,
    and `prompt-hook` stays silent.

## Why

- **Bob's step 2, verbatim:** "width and recursive depth (one eight-level ceiling and ninth-level stdout guidance)"
  (#31111). The brief asked for the guidance to cite "the actual restriction source", hence the named constant.
- **Each level costs on every read.** A lookup through the view reads each level until one holds the path, and each
  level's store has its own connections and open files. The cost grows linearly with depth, so a ceiling bounds the
  worst case. Eight leaves room above the four-generation example in the brief (trunk, zone, sub-zone, request) and
  the three levels codeteam uses today.

## Choices the designer made

- **The own layer counts as a level,** so the count is ccvcslib's lineage length, which a user can see with ccvcslib's
  own tools. The other reading (eight graphs below the own layer) is one level more.
- **A ninth level builds nothing rather than flattening.** The brief asks for guidance, not a fallback. A plain index
  of the folder from its disk would answer, but it would hide the depth problem and spend a cold-build slot.
- **One constant.** The ceiling lives in one place in the source. The guidance names it, so a user who builds Ting
  with a higher ceiling changes one line.

## Bob's rulings (2026-12-21, Director-Ting #31266)

7. **The exit code was delegated to the designer.**
   - A command given the guidance exits 1: the folder is not served, and asking again changes nothing. So a script
     that reads only the exit code is not misled into reading the guidance as an empty answer. The building note's 75
     ("try again later") would be wrong here.
   - `status` gives the guidance and exits 0, as it does with rule 78's guidance.
   - `prompt-hook` stays silent and exits 0 (rule 44).
8. "Ninth level gives stdout guidance, no plain fallback." Rule 81.

## What is left

- Nothing in the text: Bob approved the revision (creator #31642).
