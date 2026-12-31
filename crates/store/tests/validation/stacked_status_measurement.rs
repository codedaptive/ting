use std::ops::Range;
use std::process::Command;

use rusqlite::Connection;
use shared::{Language, NodeKind};
use store::{CountReads, FileWrites, IndexLayer, LayeredStore, Store, StoreBatch};

use crate::measure_support::{file_path, id, Sequence, Spent};
use crate::rows::{call, file, node, reference};
use crate::temp_dir::TempDir;

fn write_files(store: &dyn FileWrites, range: Range<usize>, seq: &mut Sequence) {
    for group in range.collect::<Vec<_>>().chunks(500) {
        let (mut files, mut nodes, mut edges, mut references) = (vec![], vec![], vec![], vec![]);
        for &f in group {
            let (path, language) = if f % 2 == 0 {
                (file_path(f), Language::Rust)
            } else {
                (file_path(f).replace(".rs", ".py"), Language::Python)
            };
            let mut record = file(&path, &format!("hash-{}", seq.next()));
            record.language = language;
            record.node_count = 9;
            files.push(record);
            let first = f * 9;
            let mut root = node(&id(first), &path, &path, 1);
            root.kind = NodeKind::File;
            root.language = language;
            nodes.push(root);
            for i in 1..=8 {
                let line = u32::try_from(i * 10).unwrap();
                let mut symbol = node(&id(first + i), &format!("method_{i}"), &path, line);
                symbol.language = language;
                edges.push(call(&symbol.id, &id(first + i % 8 + 1), Some(line)));
                if i <= 2 {
                    let other = group[seq.below(group.len())];
                    edges.push(call(&symbol.id, &id(other * 9 + i), Some(line + 1)));
                }
                if i <= 5 {
                    let mut pending = reference(&symbol.id, &format!("unknown_{i}"), &path);
                    pending.language = Some(language);
                    pending.line = line + 2;
                    references.push(pending);
                }
                nodes.push(symbol);
            }
        }
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                references: &references,
                files: &files,
            })
            .unwrap();
    }
}

fn build(dir: &TempDir) {
    let mut seq = Sequence(0x5EED);
    let base = Store::open_writer(&dir.index()).unwrap();
    write_files(&base, 0..19_000, &mut seq);
    let middle = LayeredStore::create(&dir.join("zone.db"), Box::new(base)).unwrap();
    write_files(&middle, 15_000..21_000, &mut seq);
    for f in [10, 20, 30] {
        middle.delete_file_rows(&file_path(f)).unwrap();
    }
    let top = LayeredStore::create(&dir.join("request.db"), Box::new(middle)).unwrap();
    write_files(&top, 13_000..16_000, &mut seq);
    write_files(&top, 21_000..24_000, &mut seq);
    for f in [40, 50, 20_000] {
        top.delete_file_rows(&file_path(f)).unwrap();
    }
}

fn catch_up(dir: &TempDir, run: usize) -> [Spent; 2] {
    let base = Store::open_writer(&dir.index()).unwrap();
    let path = file_path(13_000);
    let mut root = node(&id(13_000 * 9), &path, &path, 1);
    root.kind = NodeKind::File;
    let mut nodes = vec![root];
    for i in 1..=run {
        nodes.push(node(&id(13_000 * 9 + i), &format!("changed_{i}"), &path, 2));
    }
    let mut record = file(&path, &format!("changed-{run}"));
    record.node_count = nodes.len().try_into().unwrap();
    base.replace_file_rows(
        &[&path],
        &StoreBatch {
            nodes: &nodes,
            files: &[record],
            ..Default::default()
        },
    )
    .unwrap();
    let revision = base.content_revision().unwrap();
    let middle = LayeredStore::open(&dir.join("zone.db"), Box::new(base)).unwrap();
    let batch = StoreBatch::default();
    let (_, zone) = Spent::of(|| middle.write_batch_pinned(&batch, revision).unwrap());
    let revision = middle.content_revision().unwrap();
    let top = LayeredStore::open(&dir.join("request.db"), Box::new(middle)).unwrap();
    let (_, request) = Spent::of(|| top.write_batch_pinned(&batch, revision).unwrap());
    [zone, request]
}

fn cold_read(dir: &TempDir) -> [Spent; 7] {
    let (top, open) = Spent::of(|| {
        let base = Store::open_status_reader(&dir.index()).unwrap();
        let middle = LayeredStore::open_status_reader(&dir.join("zone.db"), Box::new(base)).unwrap();
        LayeredStore::open_status_reader(&dir.join("request.db"), Box::new(middle)).unwrap()
    });
    let (counts, count) = Spent::of(|| top.counts().unwrap());
    let (nodes, node) = Spent::of(|| top.node_kind_counts().unwrap());
    let (edges, edge) = Spent::of(|| top.edge_kind_counts().unwrap());
    let (languages, language) = Spent::of(|| top.file_language_counts().unwrap());
    let (parsed, parse) = Spent::of(|| top.parsed_file_counts().unwrap());
    assert!(counts.files > 0 && !nodes.is_empty() && !edges.is_empty());
    assert!(!languages.is_empty() && !parsed.is_empty());
    let total = open.add(count).add(node).add(edge).add(language).add(parse);
    [open, count, node, edge, language, parse, total]
}

#[test]
#[ignore]
fn measure_stacked_status_reads() {
    let dir = TempDir::new("stacked-status");
    println!("\ndata: {}", dir.index().display());
    println!("build: {}", Spent::of(|| build(&dir)).1.total());
    for block in ["cold", "catch-up", "shadow"] {
        if block == "shadow" {
            Connection::open(dir.join("request.db"))
                .unwrap()
                .execute("DELETE FROM hidden_totals", [])
                .unwrap();
        }
        let uptime = Command::new("uptime").output().unwrap();
        println!("{block}: {}", String::from_utf8_lossy(&uptime.stdout).trim());
        println!("run wall/cpu_ms zone_pin top_pin open counts node_kind edge_kind language parsed read_total");
        for run in 1..=3 {
            let pins = (block == "catch-up").then(|| catch_up(&dir, run));
            let reads = cold_read(&dir);
            print!("{run} wall/cpu_ms");
            if pins.is_none() {
                print!(" - -");
            }
            for spent in pins.into_iter().flatten().chain(reads) {
                let ms = |d: std::time::Duration| d.as_secs_f64() * 1e3;
                print!(" {:.3}/{:.3}", ms(spent.wall), ms(spent.cpu));
            }
            println!();
        }
    }
}
