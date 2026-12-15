# Session savings

- A valid key enables counting and display and records every answer → tests/accounts.rs::contract
- A missing key keeps credits local and leaves display off → tests/accounts.rs::anonymous
- Empty or unsafe keys cannot select a file or appear in the log → tests/accounts.rs::anonymous
- The environment enables the line without a key → tests/accounts.rs::switch
- A true configuration enables display → tests/accounts.rs::switch
- A false configuration wins over both key and environment → tests/accounts.rs::switch
- Missing, malformed, repeated and unknown settings leave the switch unset → tests/accounts.rs::switch
- Reopening the same key shares credit, including after edits → tests/accounts.rs::persistent
- Different named sessions keep independent credit → tests/accounts.rs::persistent
- Concurrent sessions with one key credit a pair only once → tests/accounts.rs::concurrent
- A broken state directory cannot prevent an answer → tests/accounts.rs::unavailable
- A full log rotates before the next record → tests/accounts.rs::rotation
- A linked log or keys file never receives writes → tests/accounts.rs::links
- Expired key files are removed without removing recent keys → tests/accounts.rs::expiry
- A client returning after thirty days starts a new credit history → tests/accounts.rs::returning_after_expiry
