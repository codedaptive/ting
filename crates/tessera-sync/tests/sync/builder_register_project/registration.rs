use super::*;

pub(super) fn refused_overlay_change_cases(cases: &mut crate::Cases) {
    for (name, options) in [
        ("change_base", RegisterOptions {
            base: Some("/another/base".into()),
            ..RegisterOptions::default()
        }),
        ("overlay_to_index", RegisterOptions {
            kind: Some(ProjectKind::Index),
            ..RegisterOptions::default()
        }),
    ] {
        cases.check(name, move || {
            let state = TempDir::new("registry-overlay-refusal-state");
            let root = TempDir::new("registry-overlay-refusal-root");
            let root_str = root.to_str().unwrap();
            register_project(&state, &root, &RegisterOptions {
                kind: Some(ProjectKind::Overlay),
                base: Some("/a/base/path".into()),
                ..RegisterOptions::default()
            }).unwrap();
            let layer_file = layer_path(&state, root_str);
            let record_file = record_path(&state, root_str);
            let layer_before = std::fs::read(&layer_file).unwrap();
            let record_before = std::fs::read(&record_file).unwrap();

            let result = register_project(&state, &root, &options);
            assert!(result.is_err(), "changing an overlay's kind or base must be refused");
            let error = result.unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
            let message = error.to_string();
            assert!(message.contains("registered as an overlay over /a/base/path"));
            assert!(!message.contains("unregister"));
            let layer = project_layer_of(&state, &root).unwrap();
            assert_eq!(layer.root, root_str);
            assert_eq!(layer.kind, ProjectKind::Overlay);
            assert_eq!(layer.base, "/a/base/path");
            assert_eq!(std::fs::read(&layer_file).unwrap(), layer_before);
            assert_eq!(std::fs::read(&record_file).unwrap(), record_before);
        });
    }
}

pub(super) fn unreadable_layer_cases(cases: &mut crate::Cases) {
    for (name, options, accepted) in [
        ("default_options", RegisterOptions::default(), true),
        ("overlay_options", RegisterOptions {
            kind: Some(ProjectKind::Overlay),
            base: Some("/a/base/path".into()),
            ..RegisterOptions::default()
        }, false),
    ] {
        cases.check(name, move || {
            let state = TempDir::new("registry-unreadable-state");
            let root = TempDir::new("registry-unreadable-root");
            register_project(&state, &root, &RegisterOptions::default()).unwrap();
            let canonical = std::fs::canonicalize(&root).unwrap();
            let layer_file = layer_path(&state, canonical.to_str().unwrap());
            let record_file = record_path(&state, canonical.to_str().unwrap());
            std::fs::create_dir_all(layer_file.parent().unwrap()).unwrap();
            std::fs::write(&layer_file, "not json").unwrap();
            let layer_before = std::fs::read(&layer_file).unwrap();
            let record_before = std::fs::read(&record_file).unwrap();

            let result = register_project(&state, &root, &options);
            if accepted {
                assert!(result.is_ok());
                assert!(layer_file.exists(), "unreadable layer must be preserved");
                assert_eq!(std::fs::read_to_string(&layer_file).unwrap(), "not json");
                assert!(!copy_in_applies(&state, &root));
            } else {
                assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
                assert_eq!(std::fs::read(&record_file).unwrap(), record_before);
                assert_eq!(std::fs::read(&layer_file).unwrap(), layer_before);
            }
        });
    }
}

pub(super) fn refused_registration_cases(cases: &mut crate::Cases) {
    for (name, options) in [
        ("overlay_without_base", RegisterOptions {
            kind: Some(ProjectKind::Overlay),
            ..RegisterOptions::default()
        }),
        ("base_without_overlay", RegisterOptions {
            base: Some("/a/base/path".into()),
            ..RegisterOptions::default()
        }),
    ] {
        cases.check(name, move || {
            let state = TempDir::new("registry-refused-state");
            let root = TempDir::new("registry-refused-root");
            let error = register_project(&state, &root, &options).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
            assert!(!record_path(&state, root.to_str().unwrap()).exists());
            assert!(!layer_path(&state, root.to_str().unwrap()).exists());
        });
    }
}

pub(super) fn copy_in_cases(cases: &mut crate::Cases) {
    for (name, options, damaged, expected) in [
        ("unregistered", None, false, true),
        ("no_base", Some(RegisterOptions::default()), false, true),
        ("overlay", Some(RegisterOptions {
            base: Some("/a/base/path".into()),
            kind: Some(ProjectKind::Overlay),
            ..RegisterOptions::default()
        }), false, false),
        ("unparsable_layer", Some(RegisterOptions::default()), true, false),
    ] {
        cases.check(name, move || {
            let state = TempDir::new("registry-copy-in-state");
            let root = TempDir::new("registry-copy-in-root");
            if let Some(opts) = options {
                register_project(&state, &root, &opts).unwrap();
            }
            if damaged {
                let canonical = std::fs::canonicalize(&root).unwrap();
                let file = layer_path(&state, canonical.to_str().unwrap());
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, "not json").unwrap();
            }
            assert_eq!(copy_in_applies(&state, &root), expected);
        });
    }
}
