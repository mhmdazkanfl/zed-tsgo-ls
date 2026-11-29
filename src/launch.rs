mod highlight_proxy;

use zed_extension_api as z;

pub(super) fn command(
    language_server_id: &z::LanguageServerId,
    worktree: &z::Worktree,
) -> z::Result<z::Command> {
    let executable = crate::typescript::executable(language_server_id)?;
    let settings = z::settings::LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;
    Ok(server_command(
        &executable,
        settings.binary,
        |overrides_arguments| highlight_proxy::Runtime::resolve(overrides_arguments, worktree),
    ))
}

fn server_command(
    executable: &std::path::Path,
    binary: Option<z::settings::CommandSettings>,
    resolve_runtime: impl FnOnce(bool) -> z::Result<highlight_proxy::Runtime>,
) -> z::Command {
    let (arguments, environment) = binary.map_or_default(|binary| (binary.arguments, binary.env));
    let overrides_arguments = arguments.is_some();
    let command = z::Command {
        command: executable
            .to_string_lossy()
            .into_owned(),
        args: arguments.unwrap_or_else(|| vec!["--lsp".into(), "--stdio".into()]),
        env: environment
            .unwrap_or_default()
            .into_iter()
            .collect(),
    };

    highlight_proxy::wrap(command, || {
        resolve_runtime(overrides_arguments)
    })
}
