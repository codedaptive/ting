use super::{RequiredChain, RequiredStep};
use crate::Revision;

#[test]
fn required_chain_records_round_trip() {
    let steps = [
        RequiredStep { branch: Some("main".into()), commit: Revision("m1".into()) },
        RequiredStep { branch: None, commit: Revision("z1".into()) },
        RequiredStep { branch: Some("zone/sub".into()), commit: Revision("s1".into()) },
    ];
    let layers = |branch, count| RequiredChain::Layers {
        head: Revision("h1".into()),
        branch,
        steps: steps[..count].to_vec(),
    };
    for chain in [
        RequiredChain::Flat,
        RequiredChain::OwnLayer,
        layers(None, 0),
        layers(None, 1),
        layers(Some("request".into()), 2),
        layers(Some("feature/one".into()), 3),
    ] {
        assert_eq!(RequiredChain::from_record(&chain.to_record()), Some(chain));
    }
    for text in ["garbage", "", "[]", "[1,null,[]]"] {
        assert_eq!(RequiredChain::from_record(text), None, "{text}");
    }
}
