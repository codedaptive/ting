pub(super) use super::stand_in_builder::script;

pub(super) const ANSWERING: &str = r#"printf '{"op":"ready","pid":%s}\n' $$
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -e 's/.*"id":\([0-9]*\).*/\1/')
  case "$line" in
    *'"op":"ensure"'*) printf '{"op":"freshness","state":{"root":"/x/r","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}\n{"id":%s,"ok":true,"result":{"kind":"ready","root":"/x/r"}}\n' "$id";;
    *'"op":"sync"'*) printf '{"id":%s,"ok":false,"error":"held elsewhere","errorName":"LockUnavailableError"}\n' "$id";;
    *) printf '{"id":%s,"ok":true}\n' "$id";;
  esac
done"#;
