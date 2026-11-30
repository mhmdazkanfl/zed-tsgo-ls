mod lsp_settings;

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
        let mut lsp_settings =
            z::settings::LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;

        let command = z::Command {
            command: "placeholder".into(),
            args: lsp_settings::binary::take_args(lsp_settings.binary.as_mut()),
            env: lsp_settings::binary::take_env(lsp_settings.binary.as_mut()),
        };

        Ok(command)
    }
}

z::register_extension!(TsgoLs);
