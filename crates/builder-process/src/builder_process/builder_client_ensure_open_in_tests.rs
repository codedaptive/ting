// codechi:test zit
use super::builder_client_test_support::script;
use super::BuilderClient;

mod integration {
    use super::*;

    #[test]
    fn sends_open_and_remembers_the_ready_root_in_its_folder() {
        let program = r#"printf '{"op":"ready","pid":1}\n'
read -r line
case "$line" in
  *'"open":true'*) printf '{"id":1,"ok":true,"result":{"kind":"ready","root":"/x/r"}}\n';;
  *) printf '{"id":1,"ok":true,"result":{"kind":"none"}}\n';;
esac
read -r line"#;
        let client = BuilderClient::start(script(program).0);
        client.ensure_open_in("/x/r/src", Some("/x/r"), Some("cg-alt"));
        assert!(client.shared.lock().open_held.contains(&("/x/r".into(), Some("cg-alt".into()))));
    }
}
