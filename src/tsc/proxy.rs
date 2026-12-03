mod launcher;

use zed_extension_api as z;

pub(super) fn command(command: z::Command, worktree: &z::Worktree) -> z::Command {
    match setup_launcher(&command, worktree) {
        Ok(proxy_command) => proxy_command,
        Err(error) => {
            eprintln!("Starting TypeScript without its proxy: {error}");
            command
        }
    }
}

fn setup_launcher(command: &z::Command, worktree: &z::Worktree) -> z::Result<z::Command> {
    let node = z::node_binary_path()?;
    let (os, _) = z::current_platform();
    let launcher = launcher::install(os)
        .map_err(|error| format!("Failed to install the TypeScript proxy launcher: {error}"))?;
    // cmd.exe falls back to a local directory if Zed starts it in a UNC worktree.
    let windows_worktree = matches!(os, z::Os::Windows).then(|| worktree.root_path());

    // Zed replaces the launcher's arguments when binary.arguments is set,
    // even to an empty list. Pass the tsc arguments through the environment.
    let config = z::serde_json::json!([command.command, command.args, windows_worktree]);
    let env = command
        .env
        .iter()
        .cloned()
        .chain([
            ("ZED_TSGO_PROXY_NODE".into(), node),
            ("ZED_TSGO_PROXY_CONFIG".into(), config.to_string()),
        ])
        .collect();

    Ok(z::Command {
        command: launcher.into(),
        args: Vec::new(),
        env,
    })
}
