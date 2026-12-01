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
        tsc::command(language_server_id, worktree)
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &z::LanguageServerId,
        worktree: &z::Worktree,
    ) -> z::Result<Option<z::serde_json::Value>> {
        Ok(Some(lsp_settings::initialization_options(
            language_server_id,
            worktree,
        )?))
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &z::LanguageServerId,
        worktree: &z::Worktree,
    ) -> z::Result<Option<z::serde_json::Value>> {
        Ok(Some(lsp_settings::workspace_configurations(
            language_server_id,
            worktree,
        )?))
    }
}

z::register_extension!(TsgoLs);
