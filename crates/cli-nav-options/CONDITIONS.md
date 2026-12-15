# cli-nav-options

- Each navigation command has its positional limit and failure prefix: tests/forms.rs::zut_each_navigation_command_has_its_positional_limit_and_failure_prefix
- ask_nav_server forwards the typed options, launch directory and start without stdin or command environment: tests/requests.rs::navigation_forwards_the_launch_directory_and_reports_each_failure
- ask_nav_server keeps stdout and stderr separate and returns the server status: tests/requests.rs::navigation_forwards_the_launch_directory_and_reports_each_failure
- ask_nav_server names the start on an absent index and exits 1: tests/requests.rs::navigation_forwards_the_launch_directory_and_reports_each_failure
- ask_nav_server adds the command failure prefix on a connection error and exits 1: tests/requests.rs::navigation_forwards_the_launch_directory_and_reports_each_failure
