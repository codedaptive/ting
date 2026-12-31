// codechi:test zut
use super::launchd_plist::launchd_plist;
use std::path::Path;

const PLAIN: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">
<plist version=\"1.0\">
<dict>
\t<key>Label</key>
\t<string>com.codedaptive.ccting</string>
\t<key>ProgramArguments</key>
\t<array>
\t\t<string>/home/u/.local/bin/ccting</string>
\t\t<string>serve</string>
\t\t<string>--mcp</string>
\t</array>
\t<key>EnvironmentVariables</key>
\t<dict>
\t\t<key>CCTING_DAEMON_INTERNAL</key>
\t\t<string>1</string>
\t\t<key>CCTING_LOGIN_SERVICE</key>
\t\t<string>1</string>
\t\t<key>CCTING_STATE_DIR</key>
\t\t<string>/home/u/.local/state/ccting</string>
\t</dict>
\t<key>WorkingDirectory</key>
\t<string>/home/u/.local/state/ccting</string>
\t<key>StandardOutPath</key>
\t<string>/home/u/.local/state/ccting/server.log</string>
\t<key>StandardErrorPath</key>
\t<string>/home/u/.local/state/ccting/server.log</string>
\t<key>RunAtLoad</key>
\t<true/>
\t<key>KeepAlive</key>
\t<true/>
</dict>
</plist>
";

#[test]
fn zut_launchd_plist_runs_the_server_and_keeps_it_alive() {
    // Every value is XML-escaped.
    let plist = launchd_plist(Path::new("/a&b<c>d\"e'f/ccting"), Path::new("/s&<"));
    for line in [
        "\t\t<string>/a&amp;b&lt;c&gt;d&quot;e&apos;f/ccting</string>",
        "\t\t<string>/s&amp;&lt;</string>",
        "\t<string>/s&amp;&lt;</string>",
        "\t<string>/s&amp;&lt;/server.log</string>",
    ] {
        assert!(plist.lines().any(|found| found == line), "no line {line:?} in\n{plist}");
    }
    assert_eq!(launchd_plist(Path::new("/home/u/.local/bin/ccting"), Path::new("/home/u/.local/state/ccting")), PLAIN);
}
