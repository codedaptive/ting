// codechi:test zut
use std::cell::Cell;

use super::{settled_scope_of, LayerScope, PlainScope, SettledScope};
use crate::Revision;
use ::source_files::ScanConfig;

#[test]
fn settled_scope_of_reads_only_eligible_scopes() {
    for (label, include, ignored, layer, plain, expected) in [
        ("include", vec!["a".into()], vec![], true, true, (None, 0, 0)),
        ("include_ignored", vec![], vec!["b".into()], true, true, (None, 0, 0)),
        ("layer", vec![], vec![], true, true, (Some("layer"), 1, 0)),
        ("plain", vec![], vec![], false, true, (Some("plain"), 1, 1)),
        ("neither", vec![], vec![], false, false, (None, 1, 1)),
    ] {
        let layer_calls = Cell::new(0);
        let plain_calls = Cell::new(0);
        let scope = settled_scope_of(
            &ScanConfig {
                include,
                include_ignored: ignored,
                exclude: vec![],
                overrides: Default::default(),
                index_folder: ".ccting".into(),
            },
            || {
                layer_calls.set(layer_calls.get() + 1);
                Ok(layer.then(|| LayerScope {
                    recorded: Revision("abc".into()),
                    previous: vec![],
                    held: Default::default(),
                }))
            },
            || {
                plain_calls.set(plain_calls.get() + 1);
                Ok(plain.then(|| PlainScope {
                    recorded: Revision("abc".into()),
                    previous: vec![],
                }))
            },
        )
        .unwrap();
        let variant = scope.map(|scope| match scope {
            SettledScope::Layer(_) => "layer",
            SettledScope::Plain(_) => "plain",
        });
        assert_eq!((variant, layer_calls.get(), plain_calls.get()), expected, "{label}");
    }
}
