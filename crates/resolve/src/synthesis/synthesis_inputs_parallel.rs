use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;
use std::thread;

use regex::Regex;

use super::has_synthesis_pattern;
use super::jsx::has_markup;
use ::resolve_base::context::ResolutionContext;

const CHUNK: usize = 128;

static JSX_INPUT_FILE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"\.(?:[cm]?[jt]sx?|vue|svelte|astro)$"));

pub(crate) fn synthesis_inputs_parallel(
    ctx: &dyn ResolutionContext,
    files: &[String],
) -> Vec<Option<(bool, Option<String>)>> {
    let Some(reads) = ctx.file_reads().filter(|_| files.len() >= CHUNK) else {
        return files.iter().map(|file| scan(file, ctx.read_file(file))).collect();
    };
    let workers = thread::available_parallelism()
        .map_or(4, usize::from)
        .min(16)
        .min(files.len());
    let next = AtomicUsize::new(0);
    let worker = || {
        let mut matches = Vec::new();
        loop {
            let chunk = next.fetch_add(1, Ordering::Relaxed);
            let Some(batch) = files.chunks(CHUNK).nth(chunk) else {
                return matches;
            };
            for (offset, file) in batch.iter().enumerate() {
                if let Some(result) = scan(file, reads.read_file(file)) {
                    matches.push((chunk * CHUNK + offset, result));
                }
            }
        }
    };
    let mut scans = vec![None; files.len()];
    thread::scope(|scope| {
        let handles: Vec<_> = (0..workers).map(|_| scope.spawn(worker)).collect();
        for handle in handles {
            let matches = handle.join().unwrap_or_else(|err| std::panic::resume_unwind(err));
            for (index, result) in matches {
                scans[index] = Some(result);
            }
        }
    });
    scans
}

fn scan(file: &str, content: Option<String>) -> Option<(bool, Option<String>)> {
    let content = content?;
    if !has_synthesis_pattern(file, &content) {
        return None;
    }
    Some((
        writes_dynamic_import(&content),
        (is_jsx_input_file(file) && has_markup(&content)).then_some(content),
    ))
}

fn writes_dynamic_import(content: &str) -> bool {
    static IMPORT_CALL: LazyLock<Result<Regex, regex::Error>> =
        LazyLock::new(|| Regex::new(r"\bimport\s*\("));
    IMPORT_CALL.as_ref().is_ok_and(|re| re.is_match(content))
}

fn is_jsx_input_file(file: &str) -> bool {
    JSX_INPUT_FILE.as_ref().is_ok_and(|re| re.is_match(file))
}
