// codechi:test zut
use super::override_cause_text::OverrideCauseText;
use crate::layer_file::OverrideCause;

#[test]
fn cause_text_round_trips_with_its_kind() {
    for (cause, stored) in [
        (OverrideCause::Name("a::b".into()), "name:a::b"),
        (OverrideCause::ModuleConfigurationFile("tsconfig.json".into()), "module-config:tsconfig.json"),
        (OverrideCause::UnpairedNode("file:42".into()), "node:file:42"),
    ] {
        assert_eq!(OverrideCauseText::encode(&cause), stored);
        assert_eq!(OverrideCauseText::decode(stored).unwrap(), cause);
    }
}
