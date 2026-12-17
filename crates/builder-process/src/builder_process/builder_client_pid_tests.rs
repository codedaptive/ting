// codechi:test zit
use super::builder_client_test_support::script;
use super::BuilderClient;

mod integration {
    use super::*;

    #[test]
    fn the_pid_is_the_childs_own() {
        // The stand-in answers its first request with its own pid ($$) as files checked.
        let body = r#"printf '{"op":"ready","pid":1}\n'; read -r line; printf '{"id":1,"ok":true,"result":{"sync":{"success":true,"cancelled":false,"filesChecked":%s,"added":[],"modified":[],"removed":[],"unchanged":0,"failed":[],"nodesRemoved":0,"edgesReattached":0,"referencesResurrected":0,"extraction":{"success":true,"cancelled":false,"filesDiscovered":0,"filesIndexed":0,"filesUnsupported":0,"filesSkipped":0,"filesErrored":0,"nodesCreated":0,"edgesCreated":0,"referencesStored":0,"errors":[],"resolutionError":null,"totalMs":0.0,"warnings":[]},"warnings":[]}}}\n' $$; read -r line"#;
        let client = BuilderClient::start(script(body).0);
        assert_eq!(
            client.sync_result("/x/r").unwrap().unwrap().files_checked,
            usize::try_from(client.pid().unwrap()).unwrap()
        );
    }
}
