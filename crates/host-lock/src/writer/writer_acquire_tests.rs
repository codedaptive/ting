// codechi:test zut
use super::WriterAcquire;

#[test]
fn a_taken_lock_may_name_no_holder() {
    let taken = WriterAcquire::Taken {
        existing: None,
        pid_path: "/p/.ccting/writer.pid".into(),
    };
    assert!(matches!(taken, WriterAcquire::Taken { existing: None, .. }));
}
