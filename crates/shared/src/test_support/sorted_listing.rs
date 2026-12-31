use crate::DirListing;

pub(super) fn sorted_listing(mut listing: DirListing) -> DirListing {
    listing.entries.sort();
    listing.unnamed.sort();
    listing
}
