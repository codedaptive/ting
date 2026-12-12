use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClientHello {
    pub ccting_client: u32,
    pub pid: u32,
    #[serde(rename = "hostPid")]
    pub host_pid: Option<u32>,
    #[serde(rename = "launchDir", skip_serializing_if = "Option::is_none")]
    pub launch_dir: Option<String>,
    pub focus: Vec<String>,
    pub tools: String,
    pub session: String,
    #[serde(rename = "tokensSaved")]
    pub tokens_saved: String,
}
