// codechi:test zit
use super::chunk_queue::ChunkQueue;
use super::pool_test_support::{chunks, inbox, received};
use std::sync::Arc;

/// Batch 0 of chunks a and b, then a forget of x, then batch 1 of chunk c.
fn around_forget(queue: &ChunkQueue) {
    queue.push(0, chunks(&["a", "b"]));
    queue.forget(&["x".into()]);
    queue.push(1, chunks(&["c"]));
}

#[test]
fn zut_recv_gives_a_forget_after_the_chunks_pushed_before_it_and_before_those_pushed_after() {
    let only_forget: fn(&ChunkQueue) = |queue| queue.forget(&["x".into()]);
    let cases: [(&str, fn(&ChunkQueue), &[(usize, &str)]); 4] = [
        (
            "one worker takes everything",
            around_forget,
            &[
                (0, "chunk 0/0 a"),
                (0, "chunk 0/1 b"),
                (0, "forget x"),
                (0, "chunk 1/0 c"),
            ],
        ),
        (
            "worker 1 starts after worker 0 took batch 0",
            around_forget,
            &[
                (0, "chunk 0/0 a"),
                (0, "chunk 0/1 b"),
                (1, "forget x"),
                (1, "chunk 1/0 c"),
                (0, "forget x"),
            ],
        ),
        (
            "each worker takes one chunk of batch 0 first",
            around_forget,
            &[
                (1, "chunk 0/0 a"),
                (0, "chunk 0/1 b"),
                (0, "forget x"),
                (1, "forget x"),
                (1, "chunk 1/0 c"),
            ],
        ),
        (
            "an idle worker gets a forget at once",
            only_forget,
            &[(0, "forget x"), (1, "forget x")],
        ),
    ];
    for (case, fill, takes) in cases {
        let queue = Arc::new(ChunkQueue::new(2));
        fill(&queue);
        for (take, (worker, expected)) in takes.iter().enumerate() {
            assert_eq!(
                received(&inbox(&queue, *worker)),
                *expected,
                "{case}: take {take}"
            );
        }
    }
}

mod integration {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn zit_recv_waits_on_another_thread_until_a_push_forget_or_close() {
        let cases: [(&str, fn(&ChunkQueue), &str); 3] = [
            ("push", |queue| queue.push(2, chunks(&["a"])), "chunk 2/0 a"),
            ("forget", |queue| queue.forget(&["x".into()]), "forget x"),
            ("close", |queue| queue.close(), "closed"),
        ];
        for (case, wake, expected) in cases {
            let queue = Arc::new(ChunkQueue::new(1));
            let waiting = inbox(&queue, 0);
            let (report, reported) = mpsc::channel();
            let got = std::thread::scope(|scope| {
                scope.spawn(|| report.send(received(&waiting)).unwrap());
                wake(&queue);
                // This bound only stops a hang; it measures nothing.
                let got = reported.recv_timeout(Duration::from_secs(30));
                // Closing lets a thread still waiting end, so the scope can join it.
                queue.close();
                got
            });
            assert_eq!(got.as_deref(), Ok(expected), "{case}");
        }
    }
}
