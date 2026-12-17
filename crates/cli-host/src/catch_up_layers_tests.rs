// codechi:test zut
use super::catch_up_layers::catch_up_layers;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[test]
fn catch_up_layers_asks_stale_overlays_bottom_first_and_stops_at_the_first_answer_not_caught_up() {
    let second = Duration::from_secs(1);
    // (row, bases top first, stale layers, the layer not caught up, bound, layers asked in order)
    let rows: [(&str, Vec<&str>, Vec<&str>, &str, Duration, Vec<&str>); 6] = [
        ("plain index", vec![], vec!["/top"], "", second, vec![]),
        ("current layers", vec!["/mid", "/bottom"], vec![], "", second, vec![]),
        ("stale top only", vec!["/mid", "/bottom"], vec!["/top"], "", second, vec!["/top"]),
        ("stale middle and top", vec!["/mid", "/bottom"], vec!["/mid", "/top"], "", second, vec!["/mid", "/top"]),
        ("middle times out", vec!["/mid", "/bottom"], vec!["/mid", "/top"], "/mid", second, vec!["/mid"]),
        ("bound zero", vec!["/mid", "/bottom"], vec!["/mid", "/top"], "", Duration::ZERO, vec![]),
    ];
    for (name, bases, stale, not_caught_up, bound, want) in rows {
        let asked: RefCell<Vec<PathBuf>> = RefCell::default();
        let bases: Vec<PathBuf> = bases.into_iter().map(PathBuf::from).collect();
        let is_stale = |layer: &Path| stale.iter().any(|s| Path::new(s) == layer);
        let catch_up = |layer: &Path, _left: Duration| {
            asked.borrow_mut().push(layer.to_path_buf());
            layer != Path::new(not_caught_up)
        };
        catch_up_layers(Path::new("/top"), &bases, is_stale, catch_up, bound);
        let want: Vec<PathBuf> = want.into_iter().map(PathBuf::from).collect();
        assert_eq!(asked.into_inner(), want, "{name}");
    }
}
