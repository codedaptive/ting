//! Test support for the builder client: the stand-in builder (`stand_in_builder`) and the scripts and checks its
//! tests share.

use std::time::Duration;

use super::client_key::client_key;
use ::index::{IndexPhase, IndexProgress};
pub(super) use super::stand_in_builder::{script, LIMIT};
use super::when_up::when_up;
use super::BuilderClient;

/// A hang guard far above load for a real child's event: the event remains the wait, and the bound fails a stuck wait.
pub(super) const HANG: Duration = Duration::from_secs(600);

/// A builder that says `ready`, answers `ensure` with a `freshness` push and `ready` for `/x/r`, `sync` with a
/// `LockUnavailableError`, anything else with `ok`, and exits when its stdin closes.
pub(super) const ANSWERING: &str = r#"printf '{"op":"ready","pid":%s}\n' $$
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -e 's/.*"id":\([0-9]*\).*/\1/')
  case "$line" in
    *'"op":"ensure"'*) printf '{"op":"freshness","state":{"root":"/x/r","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}\n{"id":%s,"ok":true,"result":{"kind":"ready","root":"/x/r"}}\n' "$id";;
    *'"op":"sync"'*) printf '{"id":%s,"ok":false,"error":"held elsewhere","errorName":"LockUnavailableError"}\n' "$id";;
    *) printf '{"id":%s,"ok":true}\n' "$id";;
  esac
done"#;

/// A builder answering the first request with `answer` (its id is 1).
pub(super) fn answering(answer: &str) -> BuilderClient {
    let body = format!(r#"printf '{{"op":"ready","pid":1}}\n'; read -r line; printf '%s\n' '{answer}'; read -r line"#);
    BuilderClient::start(script(&body).0)
}

pub(super) fn silent() -> BuilderClient {
    BuilderClient::start(script(r#"printf '{"op":"ready","pid":1}\n'; read -r line; read -r line"#).0)
}

/// A builder answering its first request, when it is `op` of `/x/r` with id 1, with three `progress` pushes for
/// request 1 (`progressed`) and one for request 9 between them, then `answer`; anything else it answers with a
/// failure.
pub(super) fn progressing(op: &str, answer: &str) -> BuilderClient {
    let body = format!(
        r#"printf '{{"op":"ready","pid":1}}\n'; read -r line
case "$line" in
  *'"op":"{op}","id":1,"root":"/x/r"'*) printf '%s\n' \
    '{{"op":"progress","request":1,"progress":{{"phase":"scanning","current":3,"total":0,"currentFile":"src/a.rs"}}}}' \
    '{{"op":"progress","request":9,"progress":{{"phase":"parsing","current":1,"total":4}}}}' \
    '{{"op":"progress","request":1,"progress":{{"phase":"parsing","current":2,"total":4,"currentFile":"src/b.rs"}}}}' \
    '{{"op":"progress","request":1,"progress":{{"phase":"resolving","current":0,"total":0}}}}' \
    '{answer}';;
  *) printf '{{"id":1,"ok":false,"error":"not the {op} request","errorName":"Error"}}\n';;
esac
read -r line"#
    );
    BuilderClient::start(script(&body).0)
}

/// The reports `progressing` pushes for request 1, in order.
pub(super) fn progressed() -> Vec<IndexProgress> {
    vec![
        IndexProgress { phase: IndexPhase::Scanning, current: 3, total: 0, current_file: Some("src/a.rs".into()) },
        IndexProgress { phase: IndexPhase::Parsing, current: 2, total: 4, current_file: Some("src/b.rs".into()) },
        IndexProgress { phase: IndexPhase::Resolving, current: 0, total: 0, current_file: None },
    ]
}

/// A builder that, for each request, pushes a `freshness` for the root `/sent/<folder>` and then answers the request
/// with a failure; `<folder>` is `cg-alt` when the request line carries `"folder":"cg-alt"`, `other` for another
/// `folder` value and `none` when the line has no `folder` key.
const SENT_FOLDER: &str = r#"printf '{"op":"ready","pid":1}\n'
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -e 's/.*"id":\([0-9]*\).*/\1/')
  case "$line" in
    *'"folder":"cg-alt"'*) sent=cg-alt;;
    *'"folder":'*) sent=other;;
    *) sent=none;;
  esac
  printf '{"op":"freshness","state":{"root":"/sent/%s","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}\n{"id":%s,"ok":false,"error":"refused","errorName":"Error"}\n' "$sent" "$id"
done"#;

/// The `folder` the request `call` sends carried on its line (`cg-alt`, `other`, `none`, or `nothing` when no
/// request was sent), with `call` run on a client of the `SENT_FOLDER` builder that holds `/x/r` in `folder` already,
/// so a call that asks only about a held root asks.
fn folder_sent(folder: Option<&str>, call: &impl Fn(&BuilderClient, Option<&str>)) -> &'static str {
    let client = BuilderClient::start(script(SENT_FOLDER).0);
    {
        let (mut state, up) = when_up(&client.shared, client.shared.lock(), LIMIT);
        assert!(up, "the stand-in came up");
        state.held.insert(client_key("/x/r", folder), ("/x/r".into(), folder.map(str::to_string)));
    }
    call(&client, folder);
    let state = client.shared.lock();
    ["cg-alt", "other", "none"]
        .into_iter()
        .find(|sent| state.fresh.contains_key(&(format!("/sent/{sent}"), None)))
        .unwrap_or("nothing")
}

/// Asserts that `call`'s request line carries `"folder":"cg-alt"` for `Some("cg-alt")` and no `folder` key for
/// `None`, the default folder (SPEC rule 39; the wire's absent field).
pub(super) fn assert_sends_folder(call: impl Fn(&BuilderClient, Option<&str>)) {
    assert_eq!(folder_sent(Some("cg-alt"), &call), "cg-alt", "a named folder is sent");
    assert_eq!(folder_sent(None, &call), "none", "the default folder is sent as no folder");
}
