// codechi:test zut
use super::identity_is_recorded::identity_is_recorded;
use ::store::identity::{IdentityRecord, OwnGeneration, OwnGenerationInputs, RecordedIdentity};

fn generation(generation: u64) -> OwnGeneration {
    OwnGeneration { folder: "/work/request".into(), index_folder: ".ccting".into(), generation }
}

fn inputs(scope: &str, outside: &str, sparse: Option<&str>) -> OwnGenerationInputs {
    OwnGenerationInputs {
        scope_digest: scope.into(),
        outside_inputs_digest: outside.into(),
        sparse_membership: sparse.map(|pattern| vec![pattern.into()]),
    }
}

#[test]
fn an_identity_is_recorded_only_when_its_generation_and_every_input_are_the_ones_held() {
    let rows = [
        ("no identity to record", None, Some((3, inputs("s", "o", None))), true),
        ("nothing recorded yet", Some((3, inputs("s", "o", None))), None, false),
        ("same inputs", Some((3, inputs("s", "o", Some("/in/")))), Some((3, inputs("s", "o", Some("/in/")))), true),
        ("scope moved", Some((3, inputs("s2", "o", None))), Some((3, inputs("s", "o", None))), false),
        ("outside inputs moved", Some((3, inputs("s", "o2", None))), Some((3, inputs("s", "o", None))), false),
        ("folder became sparse", Some((3, inputs("s", "o", Some("/in/")))), Some((3, inputs("s", "o", None))), false),
        ("another generation", Some((4, inputs("s", "o", None))), Some((3, inputs("s", "o", None))), false),
    ];
    for (name, now, held, want) in rows {
        let now = now.map(|(number, inputs)| IdentityRecord::Own {
            generation: generation(number),
            inputs,
            layers_below: Vec::new(),
        });
        let held = held.map(|(number, inputs)| RecordedIdentity::Own { generation: generation(number), inputs });
        assert_eq!(identity_is_recorded(now.as_ref(), held.as_ref()), want, "{name}");
    }
}
