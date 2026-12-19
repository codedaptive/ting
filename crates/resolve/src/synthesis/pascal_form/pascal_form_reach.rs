use crate::synthesis::{LayerHeld, LayerReach, SynthesisGraph};
use ::resolve_base::context::ResolutionContext;

const FORM_SUFFIXES: [&str; 16] = [
    "dfm", "dfM", "dFm", "dFM", "Dfm", "DfM", "DFm", "DFM",
    "fmx", "fmX", "fMx", "fMX", "Fmx", "FmX", "FMx", "FMX",
];

pub(crate) fn pascal_form_reach(
    _graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
    held: &LayerHeld,
) -> LayerReach {
    let mut reach = LayerReach::default();
    for stem in held.paths.iter().filter_map(|path| path.strip_suffix(".pas")) {
        reach.files.extend(FORM_SUFFIXES.iter()
            .map(|suffix| format!("{stem}.{suffix}"))
            .filter(|path| ctx.is_indexed_file(path)));
    }
    reach
}
