#![cfg(unix)]
// codechi:test rit

mod integration {
    use super::super::{
        install_manifest::InstallManifest, item_kind::ItemKind, manifest_item::ManifestItem,
        retire_unplaced_items::retire_unplaced_items,
    };
    use serde_json::Value;
    use shared::test_support::TempDir;
    use std::os::unix::fs::symlink;

    /// The content digest of the bytes `x`.
    const X_DIGEST: &str = "fnv1a64:af63f54c86021707";

    #[derive(Clone, Copy, Debug)]
    enum Recorded { LinkToPlaced, LinkRepointed, LinkGone, OtherBinary, HeldBinary, ServiceHeldBinary, PlacedBinary, Service }

    #[test]
    fn zit_retires_recorded_items_install_does_not_place() {
        // (recorded item, binary placed, still on disk, still recorded, manifest saved)
        for (recorded, placed, on_disk, kept, saved) in [
            (Recorded::LinkToPlaced, true, false, false, true),
            (Recorded::LinkRepointed, true, true, true, false),
            (Recorded::LinkGone, true, false, false, true),
            (Recorded::OtherBinary, true, false, false, true),
            (Recorded::OtherBinary, false, true, true, false),
            (Recorded::HeldBinary, true, true, true, false),
            (Recorded::ServiceHeldBinary, true, true, true, false),
            (Recorded::PlacedBinary, true, true, true, false),
            (Recorded::Service, true, true, true, false),
        ] {
            let t = TempDir::new("retire-unplaced");
            std::fs::create_dir(t.join("bin")).unwrap();
            let binary = t.join("bin/placed");
            std::fs::write(&binary, b"x").unwrap();
            let item = match recorded {
                Recorded::LinkToPlaced | Recorded::LinkRepointed | Recorded::LinkGone => {
                    let link = t.join("bin/short");
                    match recorded {
                        Recorded::LinkToPlaced => symlink(&binary, &link).unwrap(),
                        Recorded::LinkRepointed => symlink(t.join("elsewhere"), &link).unwrap(),
                        _ => {}
                    }
                    ManifestItem { target: Some(binary.clone()), ..ManifestItem::new(ItemKind::Link, &link) }
                }
                Recorded::OtherBinary | Recorded::HeldBinary | Recorded::ServiceHeldBinary => {
                    std::fs::write(t.join("bin/older"), b"x").unwrap();
                    ManifestItem { digest: Some(X_DIGEST.into()), ..ManifestItem::new(ItemKind::Binary, &t.join("bin/older")) }
                }
                Recorded::PlacedBinary => ManifestItem { digest: Some(X_DIGEST.into()), ..ManifestItem::new(ItemKind::Binary, &binary) },
                Recorded::Service => {
                    std::fs::write(t.join("service.plist"), b"x").unwrap();
                    ManifestItem { digest: Some(X_DIGEST.into()), ..ManifestItem::new(ItemKind::Service, &t.join("service.plist")) }
                }
            };
            // A recorded MCP entry or login service that runs the older binary holds it; any other row records a skill
            // beside the item.
            let other = match recorded {
                Recorded::HeldBinary => ManifestItem { command: Some(t.join("bin/older").display().to_string()), ..ManifestItem::new(ItemKind::Mcp, &t.join("mcp.json")) },
                Recorded::ServiceHeldBinary => ManifestItem { command: Some(t.join("bin/older").display().to_string()), ..ManifestItem::new(ItemKind::Service, &t.join("service.plist")) },
                _ => ManifestItem::new(ItemKind::Skill, &t.join("skill.md")),
            };
            let mut manifest = InstallManifest { path: t.join("install.json"), items: vec![item.clone(), other.clone()] };
            let mut out = Vec::new();
            let result = retire_unplaced_items(&mut manifest, placed.then_some(binary.as_path()), &mut out);
            assert!(result.is_ok(), "{recorded:?}: {result:?}");
            assert_eq!(std::fs::symlink_metadata(&item.path).is_ok(), on_disk, "{recorded:?} placed={placed}: on disk");
            assert!(binary.exists(), "{recorded:?}: the placed binary was touched");
            let expected = if kept { vec![item, other] } else { vec![other] };
            assert_eq!(manifest.items, expected, "{recorded:?} placed={placed}: record");
            assert_eq!(manifest.path.exists(), saved, "{recorded:?} placed={placed}: saved");
            if saved {
                let file: Value = serde_json::from_str(&std::fs::read_to_string(&manifest.path).unwrap()).unwrap();
                assert_eq!(file["items"].as_array().unwrap().len(), 1, "{file}");
                assert_eq!(file["items"][0]["kind"], "skill", "{file}");
            }
        }
    }
}
