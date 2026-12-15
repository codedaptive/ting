use server_pin_fake::FakeDeps;
use server_pin_api::PinnedOpenerDeps;
use std::path::Path;

#[test]
fn holds() {
    let root = Path::new("/repo");
    let deps = FakeDeps::new(vec![root.into()]);
    server_pin_api::contracts::pins(&deps, root, Path::new("/missing"));
    assert_eq!(*deps.logs.lock().unwrap(), ["opened pin"]);
    deps.results.lock().unwrap().insert("/other".into(), Err("closed".into()));
    assert_eq!(deps.open(Path::new("/other")).unwrap_err(), "closed");
    assert!(!deps.is_open(Path::new("/other")));
    assert_eq!(*deps.opens.lock().unwrap(), [root, Path::new("/other")]);
}
