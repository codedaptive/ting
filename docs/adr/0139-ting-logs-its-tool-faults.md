# 0139. Ting logs its tool faults, to a file a variable names

- Date of the decision: 2026-12-18
- Decided by: Bob, house rule 3, item 6 (13:0x, creator #27986, REQUIRED;
  `~/dev_docs/code-chi.ai/work/METHOD-no-false-stops-2026-12-18.md`): "Every tool fault is logged automatically: one
  line with tool, version, reason, folder and minutes lost, in one shared log." Orc-Ting asked for the line
  (#28565) because the shared log's path and line form had not come in 8 hours (creator #27990). The reasons, the
  file and the wording are the designer's, while Bob was away. This is Ting 1.1.4 item 18.

## What changed in the spec

- **New rule 74, in a section of its own at the end of the spec.**
  - Each Ting tool fault appends one JSON line with `time`, `tool`, `version`, `reason`, `folder` and
    `minutes_lost`.
  - There are six reasons, each tied to the rule where the fault happens: `job-deadline`, `status-deadline`,
    `not-ready`, `unreachable`, `wedged` and `dead-process`. A new reason is a change to the rule.
  - The file is the one `CCTING_FAULT_LOG` names. Without the variable, it is `faults.jsonl` in the state directory,
    bounded as `savings.jsonl` is.
  - Writing the line never fails, delays or stops a call or job.
  - When Dan defines the shared log, the variable points Ting at it. If Dan's line form differs, Ting writes Dan's.

## Why

- **The house rule.** A tool fault takes a slower path and work goes on. Bob wants every one logged, so that a reason
  that comes back gets a fast fix and a daily table shows the minutes lost.
- **Not waiting on Dan.** Item 18 waited on Dan's log path and line form (ADR 0135), and they had not come. With the
  line written to a file that a variable names, Ting logs now. Moving to the shared log is a setting, unless Dan's
  form differs.
- **Ting's own faults only.** Each reason is a stop that Ting itself meets: its deadlines, its not-ready answers,
  a command that cannot reach the server, a wedged server, and state that a dead process left. The slower path a
  caller takes, such as Jin running wide, is the caller's fault to log.

## Choices the designer made

- **A closed list of reasons.** Bob asked for a reason word. Each word names a fault the spec already describes, so
  the server lane can build and test each one. A refusal not on the list, such as `uninit` refused because another
  server holds the index, is not logged until the rule names it.
- **The minutes lost are what Ting can measure.** They are a stopped job's run time, or a call's time to its
  answer. The caller's time lost on its slower path is in the caller's own line.
- **Beside `savings.jsonl`, in the same form.** The keys are snake_case, as in `savings.jsonl`. The default file is
  bounded the same way (16 MiB, one older file). A test run's own state directory keeps its lines out of the user's
  log. Ting never moves or cuts a file the variable names, because the shared log is its owner's to keep.
- **`status` still answers within its bound.** Appending one line takes far less than the 2 seconds.
