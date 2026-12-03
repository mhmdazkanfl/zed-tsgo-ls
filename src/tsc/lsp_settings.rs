pub(in crate::tsc) mod binary;

use zed_extension_api as z;

const DEFAULT_INITIALIZATION_OPTIONS: &str =
    include_str!("lsp_settings/default_config/initialization_option.json");
const DEFAULT_WORKSPACE_CONFIGURATIONS: &str =
    include_str!("lsp_settings/default_config/workspace_configuration.json");

pub(crate) fn initialization_options(
    language_server_id: &z::LanguageServerId,
    worktree: &z::Worktree,
) -> z::Result<z::serde_json::Value> {
    let lsp_settings =
        z::settings::LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;

    let mut default_initialization_options: z::serde_json::Value =
        z::serde_json::from_str(DEFAULT_INITIALIZATION_OPTIONS)
            .map_err(|err| format!("Failed to parse default initialization options: {err}"))?;

    if let Some(user_initialization_options) = lsp_settings.initialization_options {
        merge_json(
            &mut default_initialization_options,
            user_initialization_options,
        );
    }

    Ok(default_initialization_options)
}

pub(crate) fn workspace_configurations(
    language_server_id: &z::LanguageServerId,
    worktree: &z::Worktree,
) -> z::Result<z::serde_json::Value> {
    let lsp_settings =
        z::settings::LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;

    let mut default_workspace_configurations: z::serde_json::Value =
        z::serde_json::from_str(DEFAULT_WORKSPACE_CONFIGURATIONS)
            .map_err(|err| format!("Failed to parse default workspace configurations: {err}"))?;

    if let Some(user_workspace_configurations) = lsp_settings.settings {
        merge_json(
            &mut default_workspace_configurations,
            user_workspace_configurations,
        );
    }

    Ok(default_workspace_configurations)
}

fn merge_json(defaults: &mut z::serde_json::Value, overrides: z::serde_json::Value) {
    match (defaults, overrides) {
        (z::serde_json::Value::Object(defaults), z::serde_json::Value::Object(overrides)) => {
            for (key, value) in overrides {
                merge_json(
                    defaults.entry(key).or_insert(z::serde_json::Value::Null),
                    value,
                );
            }
        }
        (default, value) => *default = value,
    }
}
