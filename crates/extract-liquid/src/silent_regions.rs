//! `silent_regions`: the fork's `LiquidExtractor.silentRegions`.

use super::LIQUID_TAGS;

/// The `[start, end)` regions of `view` where Liquid runs nothing: each `{% comment %}` or `{% raw %}` tag to the end
/// of its `{% endcomment %}` or `{% endraw %}`, or to the end of the text when it is never closed. Tags are read in
/// order with `LIQUID_TAGS`; inside an open region only its own closing tag counts, so a nested `comment` neither
/// opens nor closes anything.
pub(crate) fn silent_regions(view: &[u8]) -> Vec<(usize, usize)> {
    let Some(tags) = LIQUID_TAGS.as_ref() else { return Vec::new() };
    let mut regions = Vec::new();
    let mut open: Option<(&[u8], usize)> = None;
    for tag in tags.captures_iter(view) {
        let (Some(whole), Some(name)) = (tag.get(0), tag.get(1)) else { continue };
        let name = name.as_bytes();
        match open {
            Some((opened, start)) => {
                if name.strip_prefix(b"end") == Some(opened) {
                    regions.push((start, whole.end()));
                    open = None;
                }
            }
            None if name == b"comment" || name == b"raw" => open = Some((name, whole.start())),
            None => {}
        }
    }
    if let Some((_, start)) = open {
        regions.push((start, view.len()));
    }
    regions
}
