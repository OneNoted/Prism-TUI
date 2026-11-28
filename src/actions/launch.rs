use crate::error::{PrismError, Result};
use std::process::{Child, Command, Stdio};

const FLATPAK_COMMAND: &str = "flatpak run org.prismlauncher.PrismLauncher";

/// Build the argument list passed to PrismLauncher for a launch.
pub fn launch_args(instance_id: &str, account: Option<&str>, server: Option<&str>) -> Vec<String> {
    let mut args = vec!["--launch".to_string(), instance_id.to_string()];
    if let Some(profile) = account {
        args.push("--profile".into());
        args.push(profile.into());
    }
    if let Some(server_addr) = server {
        args.push("--server".into());
        args.push(server_addr.into());
    }
    args
}

fn spawn_with(command: &str, args: &[String]) -> std::io::Result<Child> {
    let mut parts = command.split_whitespace();
    let program = parts.next().unwrap_or("prismlauncher");
    let mut cmd = Command::new(program);
    cmd.args(parts).args(args);

    // Detach process output from TUI
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    // Put the launcher in its own process group so it is not part of the
    // terminal's foreground group: closing the TUI or its terminal must not
    // take the game down with it.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }

    cmd.spawn()
}

/// Start PrismLauncher for an instance and return the child handle.
///
/// `command` overrides the launcher command; otherwise `prismlauncher` is tried
/// first, then the Flatpak.
pub fn launch_instance(
    command: Option<&str>,
    instance_id: &str,
    account: Option<&str>,
    server: Option<&str>,
) -> Result<Child> {
    let args = launch_args(instance_id, account, server);

    if let Some(command) = command {
        return spawn_with(command, &args)
            .map_err(|e| PrismError::LaunchFailed(format!("{}: {}", command, e)));
    }

    match spawn_with("prismlauncher", &args) {
        Ok(child) => Ok(child),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => spawn_with(FLATPAK_COMMAND, &args)
            .map_err(|_| {
                PrismError::LaunchFailed(
                    "prismlauncher not found in PATH (set prismlauncher_command in config)".into(),
                )
            }),
        Err(e) => Err(PrismError::LaunchFailed(e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_minimal() {
        assert_eq!(launch_args("Foo", None, None), ["--launch", "Foo"]);
    }

    #[test]
    fn args_with_profile_and_server() {
        assert_eq!(
            launch_args("Foo", Some("steve"), Some("mc.example.com:25565")),
            [
                "--launch",
                "Foo",
                "--profile",
                "steve",
                "--server",
                "mc.example.com:25565"
            ]
        );
    }
}
