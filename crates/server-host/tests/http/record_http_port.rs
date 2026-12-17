// codechi:test rit
use ::server_host::http::record_http_port;
use ::shared::test_repo::TempDir;
use std::io::ErrorKind;
use std::path::Path;

fn entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn zit_the_record_is_made_once_kept_after_and_shared_by_racing_writers() {
    // No record: the port given is recorded and returned, and nothing else is left in the folder.
    let tmp = TempDir::new("http-port-record");
    let file = tmp.path.join("http-port");
    assert_eq!(record_http_port(&file, 5123).unwrap(), 5123);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "5123\n");
    assert_eq!(entries(&tmp.path), ["http-port"]);

    // An existing record is returned as it is and left unchanged, whatever port is given.
    std::fs::write(&file, "4321\n").unwrap();
    assert_eq!(record_http_port(&file, 5123).unwrap(), 4321);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "4321\n");

    // A record that is not a port is an error, and it is not replaced.
    std::fs::write(&file, "port").unwrap();
    assert_eq!(record_http_port(&file, 5123).unwrap_err().kind(), ErrorKind::InvalidData);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "port");

    // Writers racing on a missing record with different ports all get the one record's port, which is one
    // of theirs.
    let race = TempDir::new("http-port-race");
    let file = race.path.join("http-port");
    let ports: Vec<u16> = (0..8u16)
        .map(|n| {
            let file = file.clone();
            std::thread::spawn(move || record_http_port(&file, 6000 + n).unwrap())
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|t| t.join().unwrap())
        .collect();
    let recorded: u16 = std::fs::read_to_string(&file).unwrap().trim().parse().unwrap();
    assert!((6000..6008).contains(&recorded), "{recorded}");
    assert_eq!(ports, vec![recorded; 8]);
    assert_eq!(entries(&race.path), ["http-port"]);
}
