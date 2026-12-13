//! `vb_path_receiver`: what a whole VB.NET receiver path reaches.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use crate::vb_member_at::vb_member_at;
use crate::vb_receiver_at::vb_receiver_at;
use crate::vb_unescaped::vb_unescaped;
use crate::vb_receiver::VbReceiver;

/// What the receiver path `head.links…` reaches at `r`: `head` as `vb_receiver_at` reads it, then each link, unescaped,
/// as `vb_member_at` reads it through the one before (fork `pathReceiver`, vbnet-receivers.ts:1553-1561). `None` where
/// a link has no type here.
pub fn vb_path_receiver(
    head: &str,
    links: &[String],
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<VbReceiver> {
    let mut at = vb_receiver_at(head, r, ctx);
    for link in links {
        at = vb_member_at(&at?, vb_unescaped(link), r, ctx);
    }
    at
}
