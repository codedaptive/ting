# In-memory Node process table

- TABLE supplies a stateful implementation of the process contract → tests/process.rs::process_lifetime
- A read finishing before its cap returns that PID's row → tests/process.rs::read_deadline_and_ignored_term
- A read taking exactly its cap times out → tests/process.rs::read_deadline_and_ignored_term
- A read exceeding its cap consumes only the cap → tests/process.rs::read_deadline_and_ignored_term
- Failed reads retain the child status and message → tests/process.rs::read_deadline_and_ignored_term
- Explicit waits and reads advance one logical clock → tests/process.rs::read_deadline_and_ignored_term
- A TERM-resistant process stays live until KILL → tests/process.rs::read_deadline_and_ignored_term
- Signals affect only the named PID and probes are absent from signal history → tests/process.rs::read_deadline_and_ignored_term
- The lookup history records each outcome in order → tests/process.rs::read_deadline_and_ignored_term
