// codechi:test zit
use ::store::registry::Registry;
use ::store::NodeReads;

use crate::zit_own_layer_chain::Chain;

#[test]
fn zit_open_status_own_layer_reports_busy_registry() {
    let chain = Chain::new(false);
    drop(Registry::open_rebuilding(&chain.state, 100).unwrap());
    let connection = rusqlite::Connection::open(chain.state.join("ccting-graphs.db")).unwrap();
    connection.execute_batch("PRAGMA journal_mode=DELETE; BEGIN EXCLUSIVE").unwrap();

    match ::builder::open_status_own_layer(&chain.state, &chain.levels[3], None) {
        Some(Err(error)) => assert!(error.is_busy(), "{error:?}"),
        Some(Ok(_)) => panic!("expected a busy error, got an open layer"),
        None => panic!("expected a busy error, got no layer"),
    }
}

#[test]
fn zit_open_status_own_layer_reports_busy_own_generation() {
    let chain = Chain::new(false);
    let folder = &chain.levels[3];
    let guard = chain.client();
    chain.ensure(guard.client.as_ref().unwrap(), folder, &chain.commits[3], false);
    drop(guard);

    let layer = Registry::open(&chain.state).unwrap().read().unwrap().own_layers.into_iter()
        .find(|layer| layer.key.folder == folder.to_str().unwrap()).unwrap();
    let generation = layer.generations.iter()
        .find(|generation| Some(generation.generation) == layer.current_generation).unwrap();
    assert!(!generation.pins.is_empty());
    let view = ::builder::open_status_own_layer(&chain.state, folder, None).unwrap().unwrap();
    assert!(view.nodes_by_name("mainmarker").unwrap().iter().any(|node| node.name == "mainmarker"));
    drop(view);

    let connection = rusqlite::Connection::open(&generation.file).unwrap();
    connection.execute_batch("PRAGMA journal_mode=DELETE; BEGIN EXCLUSIVE").unwrap();
    assert!(
        matches!(::builder::open_status_own_layer(&chain.state, folder, None), Some(Err(error)) if error.is_busy()),
        "expected a busy error opening the own generation"
    );
}
