use super::*;

pub(super) fn validation_json_attributes_every_result_and_edge_to_its_own_definition() {
    let p = &grouping();
    for command in COMMANDS {
        let out = json(p, command, "handle", &[]);
        assert_eq!((&out["ambiguous"], &out["aggregation"]), (&json!(true), &json!("union")), "{command}");
        assert_eq!(array(&out["definitions"]).len(), 2, "{command}");
        let key = result_key(command);
        for (dir, other) in [("a", "b"), ("b", "a")] {
            let group = array(&out["definitions"])
                .iter()
                .find(|d| d["definition"]["filePath"] == format!("{dir}/svc.js"))
                .unwrap_or_else(|| panic!("{command}: no {dir}/svc.js definition"));
            assert_eq!(group["definition"]["name"], "handle");
            assert_eq!(group["definition"]["kind"], "function");
            assert_eq!(group["definition"]["startLine"], 2);
            assert_eq!(array(&group["roots"]).len(), 1);
            assert!(!array(&group[key]).is_empty(), "{command} {dir}");
            assert!(array(&group[key]).iter().all(|n| n["filePath"].as_str().unwrap().starts_with(&format!("{dir}/"))));
            assert!(!group.to_string().contains(&format!("\"filePath\":\"{other}/")), "{command} {dir}");
            let (nodes, _) = reached(p, command, &def(p, "handle", &format!("{dir}/svc.js")), 2);
            let got: HashSet<&str> = array(&group[key]).iter().map(|n| n["id"].as_str().unwrap()).collect();
            let want: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
            assert_eq!(got, want, "{command} {dir}");
            let mut ids = got.clone();
            ids.extend(array(&group["roots"]).iter().map(|r| r.as_str().unwrap()));
            assert!(!array(&group["edges"]).is_empty(), "{command} {dir}");
            for edge in array(&group["edges"]) {
                assert!(ids.contains(edge["source"].as_str().unwrap()), "{command} {edge}");
                assert!(ids.contains(edge["target"].as_str().unwrap()), "{command} {edge}");
            }
        }
    }
}

pub(super) fn validation_text_prints_each_definition_above_only_its_own_results() {
    let p = &grouping();
    for command in COMMANDS {
        let out = text(p, command, "handle", &[]);
        assert!(out.contains("2 distinct definitions") && out.contains("--file"), "{command}: {out}");
        let sections: Vec<&str> = out.split("function handle (javascript) — ").skip(1).collect();
        assert_eq!(sections.len(), 2, "{command}: {out}");
        for section in sections {
            let dir = if section.starts_with("a/svc.js:2") { "a" } else { "b" };
            assert!(section.starts_with(&format!("{dir}/svc.js:2")), "{command}: {section}");
            let expected = if command == "callees" {
                format!("{dir}/{}.js", if dir == "a" { "alpha" } else { "beta" })
            } else {
                format!("{dir}/main.js")
            };
            assert!(section.contains(&expected), "{command}: {section}");
            assert!(!section.contains(if dir == "a" { "b/" } else { "a/" }), "{command}: {section}");
        }
    }
}

pub(super) fn validation_file_narrows_to_one_definition_with_or_without_a_leading_dot_slash() {
    let p = &grouping();
    for command in COMMANDS {
        for file in ["a/svc.js", "./a/svc.js"] {
            let out = json(p, command, "handle", &["--file", file]);
            assert_eq!(array(&out["definitions"]).len(), 1, "{command} {file}");
            assert_eq!(out["definitions"][0]["definition"]["filePath"], "a/svc.js");
            assert!(array(&out["targets"]).iter().all(|n| n["filePath"] == "a/svc.js"));
            assert_eq!((&out["ambiguous"], &out["filteredOut"]), (&json!(false), &json!(false)));
            assert_eq!(out["file"], file, "{command}: `file` is the option as given");
            assert!(out.get("note").is_none(), "{command}: no note when the filter matched");
            assert!(array(&out[result_key(command)]).iter().all(|n| n["filePath"].as_str().unwrap().starts_with("a/")));
            let human = text(p, command, "handle", &["-f", file]);
            assert!(!human.contains("b/") && !human.contains("distinct definitions"), "{command}: {human}");
            assert!(human.contains(if command == "callees" { "a/alpha.js" } else { "a/main.js" }), "{command}: {human}");
        }
        let both = json(p, command, "handle", &["-f", "svc.js"]);
        assert_eq!(array(&both["definitions"]).len(), 2, "{command}: a suffix of both files keeps both");
        assert_eq!(both["filteredOut"], false);
    }
}

pub(super) fn validation_a_file_matching_no_definition_shows_all_with_the_note_in_json_and_as_a_warning() {
    let p = &grouping();
    let note = "no definition of \"handle\" matches file \"missing.js\" — showing all definitions instead.";
    for command in COMMANDS {
        let (out, raw) = json_text(p, command, "handle", &["--file", "missing.js"]);
        assert_eq!((&out["filteredOut"], &out["note"]), (&json!(true), &json!(note)), "{command}");
        assert_eq!(array(&out["definitions"]).len(), 2);
        let order: Vec<usize> = ["\"aggregation\"", "\"file\"", "\"filteredOut\"", "\"note\"", "\"definitions\""]
            .iter()
            .map(|k| raw.find(k).unwrap_or_else(|| panic!("{command}: no {k}")))
            .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{command}: key order {raw}");
        let human = text(p, command, "handle", &["--file", "missing.js"]);
        assert!(human.starts_with(&format!("{} {note}\n", G.warn)), "{command}: the warning leads stdout: {human}");
    }
}

pub(super) fn validation_without_a_file_the_json_omits_file_and_note() {
    let p = &grouping();
    for command in COMMANDS {
        let (out, _) = json_text(p, command, "handle", &[]);
        assert!(out.get("file").is_none() && out.get("note").is_none(), "{command}: {out}");
        assert_eq!(out["filteredOut"], false);
    }
}
