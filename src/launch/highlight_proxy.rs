mod launcher;

use zed_extension_api as z;

const PROXY: &str = include_str!("highlight_proxy.cjs");

pub(super) struct Runtime {
    node: String,
    directory: std::path::PathBuf,
    launcher: Option<&'static str>,
    windows_worktree: Option<String>,
}

impl Runtime {
    pub(super) fn resolve(overrides_arguments: bool, worktree: &z::Worktree) -> z::Result<Self> {
        let node = z::node_binary_path()?;
        let directory = std::env::current_dir()
            .map_err(|error| format!("Failed to resolve the extension directory: {error}"))?;
        // Zed overwrites the command arguments when binary.arguments is set.
        // Select a launcher that configures the proxy through its environment.
        let os = z::current_platform().0;
        let launcher = overrides_arguments
            .then(|| launcher::install(os))
            .transpose()?;
        // cmd.exe falls back to a local directory if Zed starts it in a UNC worktree.
        let windows_worktree =
            (overrides_arguments && matches!(os, z::Os::Windows)).then(|| worktree.root_path());
        Ok(Self {
            node,
            directory,
            launcher,
            windows_worktree,
        })
    }
}

pub(super) fn wrap(
    mut command: z::Command,
    resolve_runtime: impl FnOnce() -> z::Result<Runtime>,
) -> z::Command {
    match resolve_runtime() {
        Ok(runtime) => attach_highlight_proxy(&mut command, runtime),
        Err(error) => {
            eprintln!("Starting TypeScript without its document highlight proxy: {error}");
        }
    }
    command
}

fn attach_highlight_proxy(command: &mut z::Command, runtime: Runtime) {
    let executable = runtime
        .directory
        .join(&command.command)
        .to_string_lossy()
        .into_owned();

    if let Some(launcher) = runtime.launcher {
        command.command = launcher.into();
        command.env.extend([
            (
                "ZED_TSGO_PROXY_NODE".into(),
                runtime.node,
            ),
            (
                "ZED_TSGO_PROXY_CONFIG".into(),
                z::serde_json::json!([
                    executable,
                    command.args,
                    runtime.windows_worktree
                ])
                .to_string(),
            ),
        ]);
        return;
    }

    command.command = runtime.node;
    command.args.splice(
        0..0,
        [
            "--input-type=commonjs".into(),
            "--eval".into(),
            [PROXY, "\nrun();"].concat(),
            "--".into(),
            executable,
        ],
    );
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Output, Stdio};
    use std::time::{Duration, Instant};

    use zed_extension_api as z;

    use super::{Runtime, wrap};

    fn server_command(args: &[&str]) -> z::Command {
        z::Command {
            command: "node_modules/typescript/tsc".into(),
            args: args
                .iter()
                .map(|arg| (*arg).into())
                .collect(),
            env: vec![(
                "HIGHLIGHT_PROXY_TEST".into(),
                "fixture".into(),
            )],
        }
    }

    fn runtime() -> Runtime {
        Runtime {
            node: "zed-node".into(),
            directory: PathBuf::from("extension"),
            launcher: None,
            windows_worktree: None,
        }
    }

    fn assert_launch_matches(actual: &z::Command, expected: &z::Command) {
        assert_eq!(actual.command, expected.command);
        assert_eq!(actual.args, expected.args);
        assert_eq!(actual.env, expected.env);
    }

    #[test]
    fn configured_arguments_use_a_launcher_with_the_server_arguments_in_its_environment() {
        let argument_lists: &[&[&str]] = &[
            &["--lsp", "--stdio"],
            &[
                "--lsp",
                "--stdio",
                "--logFile",
                "a & b with \"quotes\"",
            ],
            &[],
        ];
        for args in argument_lists {
            let expected = server_command(args);
            let binary = z::settings::CommandSettings {
                path: None,
                arguments: Some(expected.args.clone()),
                env: Some(expected.env.iter().cloned().collect()),
            };

            let launch = super::super::server_command(
                Path::new(&expected.command),
                Some(binary),
                |overrides_arguments| {
                    assert!(overrides_arguments);
                    Ok(Runtime {
                        launcher: Some("tsgo-highlight-proxy.sh"),
                        ..runtime()
                    })
                },
            );

            assert_eq!(
                launch.command,
                "tsgo-highlight-proxy.sh"
            );
            assert_eq!(launch.args, expected.args);
            let env: std::collections::HashMap<_, _> = launch.env.into_iter().collect();
            assert_eq!(env["HIGHLIGHT_PROXY_TEST"], "fixture");
            assert_eq!(env["ZED_TSGO_PROXY_NODE"], "zed-node");
            let config: (String, Vec<String>, Option<String>) =
                z::serde_json::from_str(&env["ZED_TSGO_PROXY_CONFIG"]).unwrap();
            assert_eq!(
                config.0,
                Path::new("extension")
                    .join(expected.command)
                    .to_string_lossy()
            );
            assert_eq!(config.1, expected.args);
            assert_eq!(config.2, None);
        }
    }

    #[test]
    fn default_arguments_keep_the_proxy_when_only_environment_is_configured() {
        let direct = server_command(&["--lsp", "--stdio"]);
        let binary = z::settings::CommandSettings {
            path: None,
            arguments: None,
            env: Some(direct.env.iter().cloned().collect()),
        };

        let launch = super::super::server_command(
            Path::new(&direct.command),
            Some(binary),
            |overrides_arguments| {
                assert!(!overrides_arguments);
                Ok(runtime())
            },
        );

        assert_eq!(launch.command, "zed-node");
        assert_eq!(
            launch.args[..2],
            ["--input-type=commonjs", "--eval"]
        );
        assert_eq!(launch.args[5..], direct.args);
        assert_eq!(launch.env, direct.env);
    }

    #[test]
    fn a_runtime_lookup_failure_keeps_the_direct_server_launch() {
        let args = ["--lsp", "--stdio", "--locale", "en"];

        let launch = wrap(server_command(&args), || {
            Err("Node is unavailable".into())
        });

        assert_launch_matches(&launch, &server_command(&args));
    }

    fn wait_for_proxy(mut child: Child) -> Output {
        let deadline = Instant::now() + Duration::from_secs(5);
        while child.try_wait().unwrap().is_none() {
            if Instant::now() >= deadline {
                let _ = child.kill();
                let output = child.wait_with_output().unwrap();
                panic!(
                    "The highlight proxy did not exit: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        child.wait_with_output().unwrap()
    }

    #[test]
    #[ignore = "requires Node.js on PATH"]
    fn the_generated_launch_runs_the_embedded_proxy_and_preserves_server_options() {
        let node = Command::new("node")
            .args(["-p", "process.execPath"])
            .output()
            .expect("Node.js must be available on PATH");
        assert!(node.status.success());
        let node = String::from_utf8(node.stdout)
            .unwrap()
            .trim()
            .to_owned();
        let executable = std::path::Path::new(&node);
        let directory = executable
            .parent()
            .unwrap()
            .to_path_buf();
        let worktree = tempfile::tempdir().unwrap();
        let server = r#"
            const assert = require("node:assert/strict");
            assert.deepEqual(process.argv.slice(1), ["--lsp", "--stdio", "with spaces"]);
            assert.equal(process.env.HIGHLIGHT_PROXY_TEST, "fixture");
            process.stdin.pipe(process.stdout);
        "#;
        let mut direct = server_command(&[
            "-e",
            server,
            "--",
            "--lsp",
            "--stdio",
            "with spaces",
        ]);
        direct.command = executable
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let launch = wrap(direct, || {
            Ok(Runtime {
                node,
                directory,
                launcher: None,
                windows_worktree: None,
            })
        });
        let body = r#"{"jsonrpc":"2.0","id":1,"method":"textDocument/documentHighlight","params":{"textDocument":{"uri":"file:///work/(entry).ts"},"position":{"line":0,"character":6}}}"#;
        let request = format!(
            "Content-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let mut sut = Command::new(launch.command)
            .args(launch.args)
            .envs(launch.env)
            .current_dir(worktree.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();

        sut.stdin
            .take()
            .unwrap()
            .write_all(request.as_bytes())
            .unwrap();
        let output = wait_for_proxy(sut);

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8(output.stdout).unwrap();
        let (_, response_body) = text.split_once("\r\n\r\n").unwrap();
        let response: z::serde_json::Value = z::serde_json::from_str(response_body).unwrap();
        assert_eq!(
            response["params"]["textDocument"]["uri"],
            "file:///work/%28entry%29.ts"
        );
    }
}
