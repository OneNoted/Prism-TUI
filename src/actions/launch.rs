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

/// Split a command line into words, honouring single and double quotes
/// (and `\"` / `\\` inside double quotes). No shell is involved.
pub fn split_command(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut started = false; // distinguishes an empty quoted word from no word
    let mut quote: Option<char> = None;
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        match quote {
            Some(q) if c == q => quote = None,
            Some('"') if c == '\\' => match chars.peek() {
                Some(&next) if next == '"' || next == '\\' => {
                    current.push(next);
                    chars.next();
                }
                _ => current.push(c),
            },
            Some(_) => current.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                started = true;
            }
            None if c.is_whitespace() => {
                if started || !current.is_empty() {
                    words.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            None => current.push(c),
        }
    }
    if started || !current.is_empty() {
        words.push(current);
    }
    words
}

fn spawn_with(command: &str, args: &[String]) -> std::io::Result<Child> {
    let mut parts = split_command(command).into_iter();
    let program = parts.next().unwrap_or_else(|| "prismlauncher".to_string());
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
    fn split_plain_and_quoted_commands() {
        assert_eq!(
            split_command("flatpak run org.prismlauncher.PrismLauncher"),
            ["flatpak", "run", "org.prismlauncher.PrismLauncher"]
        );
        assert_eq!(
            split_command(r#""/opt/Prism Launcher/prismlauncher" --dir '/a b'"#),
            ["/opt/Prism Launcher/prismlauncher", "--dir", "/a b"]
        );
        assert_eq!(split_command(r#"a "b \"c\"" """#), ["a", r#"b "c""#, ""]);
        assert!(split_command("   ").is_empty());
    }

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
