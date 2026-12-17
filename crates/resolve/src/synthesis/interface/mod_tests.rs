// codechi:test zit
//! Public pass signature (4fdda779, callback-synthesizer.ts:1740).

use crate::synthesis::SynthPass;

#[test]
fn the_module_export_fits_the_registry_run_slot() {
    let pass = SynthPass {
        name: "ifaceEdges",
        gate: |_| true,
        run: super::interface_override_edges,
    };
    assert_eq!(pass.name, "ifaceEdges");
}
