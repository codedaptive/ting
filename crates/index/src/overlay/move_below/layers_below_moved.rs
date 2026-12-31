use ::store::layer_file::LayerBelow;

pub(crate) fn layers_below_moved(recorded: &[LayerBelow], now: &[LayerBelow]) -> bool {
    recorded != now
}
