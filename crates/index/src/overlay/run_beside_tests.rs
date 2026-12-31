// codechi:test zut
use std::sync::mpsc::channel;
use std::thread::current;

use super::run_beside::run_beside;

#[test]
fn run_beside_answers_both_results_with_the_first_on_another_thread() {
    let here_thread = current().id();
    let (sent, received) = channel();
    let (beside, here) = run_beside(
        move || {
            sent.send(current().id()).unwrap();
            vec!["src/a.rs".to_string(), "src/b.rs".to_string()]
        },
        || received.recv().unwrap(),
    );
    assert_eq!(beside, vec!["src/a.rs".to_string(), "src/b.rs".to_string()]);
    assert_ne!(
        here, here_thread,
        "the first closure runs beside the caller, while the second waits on it"
    );
}

#[test]
#[should_panic(expected = "walk failed")]
fn run_beside_passes_on_a_panic_of_the_first() {
    let _ = run_beside(|| -> u8 { panic!("walk failed") }, || 1);
}
