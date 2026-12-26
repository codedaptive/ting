// codechi:test zut
use super::rank_fixture::{catalog, ids, node, nodes_of};

#[test]
fn context_candidates_choose_answer_key_windows_and_propagate_reader_errors() {
    for case in ["distinctive", "per_name", "error"] {
        let (nodes, names, limit) = match case {
            "distinctive" => {
                let mut nodes = vec![node("rare", "RareService", "src/a.rs")];
                for i in 0..60 {
                    nodes.push(node(&format!("n{i}"), "run", &format!("src/z{i}.rs")));
                }
                nodes.push(node("wanted", "run", "src/a.rs"));
                (nodes, vec!["RareService".into(), "RUN".into()], 16)
            }
            _ => {
                let nodes = (1..=20).rev().map(|i| ::shared::Node {
                    start_line: i,
                    ..node(&format!("n{:02}", 21 - i), "run", "same.rs")
                }).collect();
                (nodes, vec!["run".into()], 8)
            }
        };
        let result = catalog(&nodes).context_candidates(&names, &[], limit, &|ids| {
            if case == "error" { Err("fetch failed".into()) } else { nodes_of(&nodes, ids) }
        });
        if case == "error" {
            assert_eq!(result.unwrap_err(), "fetch failed", "{case}");
            continue;
        }
        let hits = result.unwrap();
        if case == "distinctive" {
            assert_eq!(hits[0].score, 21.0, "{case}");
            assert!(hits.iter().any(|h| h.id == "rare"), "{case}");
            assert!(hits.iter().any(|h| h.id == "wanted" && h.score == 21.0), "{case}");
        } else {
            assert_eq!(ids(&hits, |h| &h.id), ["n20", "n19", "n18", "n17", "n16", "n15", "n14", "n13"], "{case}");
        }
    }
}
