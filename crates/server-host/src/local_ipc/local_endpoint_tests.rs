// codechi:test rit
// A real Unix listener and its connections: an integration test (rule 11).
#[cfg(unix)]
mod integration {
    use super::super::{local_endpoint, LocalListener, LocalStream};
    use ::shared::test_repo::TempDir;

    #[test]
    fn zit_the_client_end_names_the_socket_and_the_server_end_names_nothing() {
        let tmp = TempDir::new("local-endpoint");
        let path = tmp.join("s.sock");
        let listener = LocalListener::bind(&path).unwrap();
        let client = LocalStream::connect(&path).unwrap();
        let (server, _) = listener.accept().unwrap();
        // (case, stream, expected)
        let rows = [
            ("client end", &client, Some(path.display().to_string())),
            ("server end", &server, None),
        ];
        for (case, stream, expected) in rows {
            assert_eq!(local_endpoint(stream), expected, "{case}");
        }
    }
}
