use super::commit_scope_digest_with_facts;
use ::source_files::hash_content;

#[test]
fn commit_scope_digest_with_facts_frames_each_revision_before_the_same_rules() {
    let rules = "rule\x004\0out/common-exclude\x003\0gen";
    let rows = [
        (None, None, "ccting.json\0absent\0.gitignore\0absent\0"),
        (Some(&b"{}"[..]), Some(&b""[..]), "ccting.json\x002\0{}.gitignore\x000\0"),
        (Some("é".as_bytes()), Some(&b"\xff\x01"[..]), "ccting.json\x002\0é.gitignore\0hex\0ff01"),
    ];
    for (config, ignore, expected) in rows {
        let mut reads = Vec::new();
        let digest = commit_scope_digest_with_facts(rules, |name| {
            reads.push(name.to_owned());
            match name {
                "ccting.json" => config,
                ".gitignore" => ignore,
                _ => None,
            }
            .map(<[u8]>::to_vec)
        });
        assert_eq!(reads, ["ccting.json", ".gitignore"]);
        assert_eq!(digest, hash_content(&format!("{expected}{rules}")), "{expected:?}");
    }
}
