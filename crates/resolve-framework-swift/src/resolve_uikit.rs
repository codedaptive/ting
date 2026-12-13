//! UIKit's ordered controller, view, cell and protocol conventions.

use ::resolve_base_model::context::ResolutionContext;
use resolve_visibility::framework_result;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;
use ::shared_model::NodeKind;

pub(crate) fn resolve_uikit(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    if r.language != Language::Swift {
        return None;
    }
    let name = &r.reference_name;
    let patterns: &[(bool, &[NodeKind], &[&str], f64)] = &[
        (
            name.ends_with("ViewController"),
            &[NodeKind::Class],
            &[
                "/ViewControllers/",
                "/ViewController/",
                "/Controllers/",
                "/Screens/",
            ],
            0.85,
        ),
        (
            name.ends_with("View") && !name.ends_with("ViewController"),
            &[NodeKind::Class],
            &["/Views/", "/View/", "/UI/", "/Components/"],
            0.8,
        ),
        (
            name.ends_with("Cell"),
            &[NodeKind::Class],
            &[
                "/Cells/",
                "/Cell/",
                "/Views/",
                "/TableViewCells/",
                "/CollectionViewCells/",
            ],
            0.85,
        ),
        (
            name.ends_with("Delegate") || name.ends_with("DataSource"),
            &[NodeKind::Protocol],
            &[],
            0.8,
        ),
    ];
    patterns
        .iter()
        .filter(|(applies, _, _, _)| *applies)
        .find_map(|(_, kinds, dirs, confidence)| framework_result(r, ctx, kinds, dirs, *confidence))
}
