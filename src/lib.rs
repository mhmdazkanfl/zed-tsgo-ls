mod lsp_settings;
mod tsc;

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
        Ok(tsc::command(language_server_id, worktree)?)
    }
}

z::register_extension!(TsgoLs);
