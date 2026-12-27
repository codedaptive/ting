use super::framework_view::FrameworkView;
use super::marker_stamp::MarkerStamp;

pub(crate) fn stat_markers(view: &FrameworkView<'_>, paths: &[String]) -> Vec<(String, MarkerStamp)> {
    paths
        .iter()
        .map(|path| {
            let stamp = if (view.is_left_out)(path) {
                MarkerStamp::Revision(view.head.clone())
            } else {
                MarkerStamp::Stat(
                    std::fs::metadata(view.folder.join(path))
                        .ok()
                        .and_then(|meta| Some((meta.modified().ok()?, meta.len()))),
                )
            };
            (path.clone(), stamp)
        })
        .collect()
}
