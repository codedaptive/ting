# 0141. A job a caller asks for runs first

- Date of the decision: 2026-12-19
- Decided by: the designer, while Bob was away. It keeps Orc-Ting's pick (#28712) and adds three lines to close
  gaps. Creator raised it as a fast fix (#28711): on alpha, 137 overlays were registered, and a join waited 12 to 20
  jobs back on the one overlay builder. `ccting index` only answered with the queued note again. This applies Bob's
  house rule 3, that only a failing test or build stops work, to the builder queue. Bob reviews it on his return.

## What changed in the spec

- **Rule 10.** Each builder still runs one job at a time and preempts none. It no longer runs its jobs strictly in the
  order they were queued.
  - A call asks for a queued job when it does one of these:
    - waits for the job, as a command waits for its own (rule 40);
    - gives rule 39's building note in the job's place;
    - gives rule 11's guidance while a layer catches up.
  - From then on, that job runs ahead of every queued job no caller has asked for. Within each of the two groups,
    queue order holds.
  - A job an asked-for job waits for is asked for too, such as a layer's base build.
  - `status` and `project list` ask for nothing.
  - Rule 39's queue place counts the jobs that will run before the job.
  - A cold-build slot goes first to an asked-for build.
- **Rule 40.** `init` and `index` on an overlay whose layer build is queued still answer at once with the queued note.
  They now also ask for the build, so it moves ahead.

## Why

- **Background work must not hold up a waiting caller.** Registration queues a layer build for every folder at once
  (rule 10, `project register`), so on a machine with many folders the queue fills with builds nobody is waiting for.
  In strict queue order, a caller who needs one folder now waits behind all of them, and asking again changes nothing.
  Under house rule 3, that wait is a stop no test or build caused.
- **Registration stays eager.** Building a layer only when it is first used would make every first open slow and
  leave `status` nothing to show. Running the asked-for jobs first fixes the backlog without that cost.

## Choices the designer made

- **The two groups keep their queue order.** An asked-for job does not jump ahead of an earlier one that was also
  asked for. A job nobody asked for runs whenever no asked-for job is queued ahead of it.
- **What a job waits for moves with it.** Without this, an asked-for layer would still wait for a base build sitting
  behind the queue on the base builder, or for a cold-build slot.
- **Reading `status` stays a read.** A `status` call that moved jobs would change what it reads, and rule 10 says
  reading `status` changes nothing.
- **Nothing is preempted.** A running job finishes, so a job is never cut short (rule 56) for another's sake.
