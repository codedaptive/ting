use super::framework_view::FrameworkView;
use super::marker_stamp::MarkerStamp;
use super::stat_markers::stat_markers;
use super::DetectionContext;

pub(crate) fn detect_framework_names_stamped(
    view: &FrameworkView<'_>,
    files: &[String],
) -> (Vec<String>, Vec<(String, MarkerStamp)>) {
    let context = DetectionContext::new(view.folder, files, view.files);
    let names = context.framework_names();
    (names, stat_markers(view, &context.probed()))
}
