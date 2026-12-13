//! `OVERLAY_BUILD_KEY`: the overlay's metadata key of a build under way.

/// The overlay store's metadata key that reads "1" while a build is under way and empty otherwise. `build_overlay`
/// sets it in the same write as the pin, before any row, and the build's sync clears it as its last write, so an
/// overlay holding it may hold partial rows and `finish_overlay` is meant to finish the build before the stack answers.
pub const OVERLAY_BUILD_KEY: &str = "overlay_build_under_way";

/// The overlay store's metadata key holding the scope digest (`scope_digest` of its folder, server spec rule 11, Scope
/// files) that its last finished build read: `build_overlay` empties it in the write that marks the build under way,
/// and `sync_overlay` records it with the layer's commit in the build's last write. `catch_up_overlay` rebuilds a
/// current layer whose value is absent, empty or not its folder's digest now.
///
/// It is not `SCOPE_DIGEST_KEY` because the handle's `metadata` read is merged (the overlay's value, else the base's):
/// a layer that recorded no digest of its own would read the base's. `catch_up_overlay` reads this key with
/// `LayeredStore::own_metadata`, the layer's own value alone, so a layer that recorded none reads `None`, over a
/// full-index base or a stacked layer alike.
pub const LAYER_SCOPE_DIGEST_KEY: &str = "layer_scope_digest";

/// The base store's metadata key holding the fold under way, `{"from": "<old commit>", "paths": [..]}`: the commit
/// the base claimed before the fold and every path the fold syncs. Written before the fold's first row (by no fold that writes none) and cleared
/// with the landed revision's stamp, so a fold that stops between the two is folded again over the same paths. Empty
/// or absent when no fold is under way.
pub const FOLD_IN_KEY: &str = "fold_in_under_way";
