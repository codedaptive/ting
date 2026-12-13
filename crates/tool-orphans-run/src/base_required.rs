//! `base_required`: the guidance line when orphans is called without a base ref (fork 4fdda779
//! src/extensions/queries/orphans/index.ts:72-74, `runOrphans`'s first check).

/// The line `run_orphans` answers when `base` is missing or empty, else `None`. Public so the CLI can print the same
/// line before it opens any index.
pub fn base_required(base: Option<&str>) -> Option<&'static str> {
    base.is_none_or(str::is_empty).then_some(
        "✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD",
    )
}
