use zed_extension_api as z;

struct TsgoLs;

impl z::Extension for TsgoLs {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &z::LanguageServerId,
        worktree: &z::Worktree,
    ) -> z::Result<z::Command> {
        let lsp_settings =
            z::settings::LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;

        let (args, env) = lsp_settings
            .binary
            .map_or_default(|binary| (binary.arguments, binary.env));

        let command = z::Command {
            command: "placeholder".into(),
            args: args.unwrap_or_else(|| vec!["--lsp".into(), "--stdio".into()]),
            env: env.unwrap_or_default().into_iter().collect(),
        };

        Ok(command)
    }
}

z::register_extension!(TsgoLs);
