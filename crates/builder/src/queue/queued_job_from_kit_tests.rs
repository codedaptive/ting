// codechi:test zit
use queuekit::{Job, JobId, HLC};

use super::kit_job::kit_job;
use super::queue_test_support::job;
use super::queued_job_from_kit::queued_job_from_kit;
use super::JobKind;

fn stamp() -> HLC {
    HLC { physical_time: 1, logical_count: 0, node_id: 1 }
}

#[test]
fn a_written_job_reads_back_the_same() {
    let mut retry = job("abcd", JobKind::CatchUp, "/r");
    retry.attempt = 3;
    retry.not_before_ms = 9_000;
    assert_eq!(queued_job_from_kit(&kit_job(&retry, stamp()).unwrap()), Some(retry));
}

#[test]
fn a_row_that_is_not_a_builder_job_reads_as_none() {
    let mut row = kit_job(&job("abcd", JobKind::Sync, "/r"), stamp()).unwrap();
    row.payload = b"not json".to_vec();
    assert_eq!(queued_job_from_kit(&row), None);
    let unknown = Job { id: JobId("e".into()), payload: br#"{"kind":"maintain-kit-release","root":"/"}"#.to_vec(), ..row };
    assert_eq!(queued_job_from_kit(&unknown), None, "a kind this Ting does not know, such as one an older Ting queued");
}

#[test]
fn missing_optional_fields_read_as_their_defaults() {
    let mut row = kit_job(&job("abcd", JobKind::Sync, "/r"), stamp()).unwrap();
    row.payload = br#"{"kind":"open","root":"/r"}"#.to_vec();
    assert_eq!(queued_job_from_kit(&row), Some(job("abcd", JobKind::Open, "/r")));
}
