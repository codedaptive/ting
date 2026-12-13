//! Shortest trailing path labels that remain unique across sections and pointers.
use std::collections::HashMap;
pub fn shortest_unique_suffixes(paths: &[String]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for path in paths {
        let segs = path.split('/').collect::<Vec<_>>();
        let mut n = 1;
        while n < segs.len() {
            let suffix = segs[segs.len() - n..].join("/");
            if !paths.iter().any(|p| p != path && (p == &suffix || p.ends_with(&format!("/{suffix}")))) {
                break;
            }
            n += 1;
        }
        out.insert(path.clone(), segs[segs.len() - n..].join("/"));
    }
    out
}
