//! `nearest_file`: of several files, the one nearest another.

/// The file whose path shares the most leading directories with `from`, the first of those that tie; the only one
/// when there is one, `None` when there is none (the fork's `nearest`, pascal-scope.ts:1041-1057).
pub(crate) fn nearest_file(files: &[String], from: &str) -> Option<String> {
    if files.len() <= 1 {
        return files.first().cloned();
    }
    let dirs: Vec<&str> = from.split('/').collect();
    let mut best: Option<(&String, usize)> = None;
    for file in files {
        let score = file.split('/').zip(&dirs).take_while(|(a, b)| a == *b).count();
        if best.is_none_or(|(_, top)| score > top) {
            best = Some((file, score));
        }
    }
    best.map(|(file, _)| file.clone())
}
