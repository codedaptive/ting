// codechi:test zut
use std::path::Path;

use super::open_connection::OpenConnection;
use super::open_connections::open_connections;

#[test]
fn live_connections_are_counted_per_path() {
    let a = Path::new("temp-store-open-connection-a.db");
    let b = Path::new("temp-store-open-connection-b.db");
    let mut opens = Vec::new();
    for (path, expected) in [
        (Some(a), (1, 0)),
        (Some(b), (1, 1)),
        (Some(a), (2, 1)),
        (None, (1, 1)),
        (None, (1, 0)),
        (None, (0, 0)),
    ] {
        match path {
            Some(path) => opens.push(OpenConnection::count(path)),
            None => drop(opens.pop()),
        }
        assert_eq!((open_connections(a), open_connections(b)), expected, "{path:?}");
    }
}
