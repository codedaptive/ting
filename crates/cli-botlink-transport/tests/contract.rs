#[path = "cases/bot_client_hello_tests.rs"]
mod bot_client_hello_tests;
#[path = "cases/botlink_command_tests.rs"]
mod botlink_command_tests;
#[path = "cases/connect_bot_transport_tests.rs"]
mod connect_bot_transport_tests;
#[path = "cases/connect_http_transport_tests.rs"]
mod connect_http_transport_tests;
#[path = "cases/other_version_refusal_tests.rs"]
mod other_version_refusal_tests;
#[path = "cases/reach_bot_server_tests.rs"]
mod reach_bot_server_tests;
#[path = "cases/recorded_http_url_tests.rs"]
mod recorded_http_url_tests;
#[path = "cases/socket_exchange_tests.rs"]
mod socket_exchange_tests;
#[path = "cases/test_daemon.rs"]
mod test_daemon;

static MEASUREMENTS: std::sync::Mutex<()> = std::sync::Mutex::new(());
