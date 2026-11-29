use zed_extension_api as z;

pub(super) fn initialization_options() -> z::serde_json::Value {
    z::serde_json::json!({
        "codeLensShowLocationsCommandName": "editor.action.showReferences",
    })
}

pub(super) fn workspace_configuration(
    language_server_id: &z::LanguageServerId,
    worktree: &z::Worktree,
) -> z::Result<z::serde_json::Value> {
    let settings = z::settings::LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;
    let tab_size = z::settings::LanguageSettings::for_worktree(Some("TypeScript"), worktree)
        .or_else(|_| z::settings::LanguageSettings::for_worktree(None, worktree))
        .ok()
        .map(|settings| settings.tab_size.get());

    Ok(with_editor_defaults(
        settings.settings,
        tab_size,
    ))
}

fn with_editor_defaults(
    settings: Option<z::serde_json::Value>,
    tab_size: Option<u32>,
) -> z::serde_json::Value {
    let mut settings =
        settings.unwrap_or_else(|| z::serde_json::Value::Object(z::serde_json::Map::new()));
    let z::serde_json::Value::Object(sections) = &mut settings else {
        return settings;
    };
    let z::serde_json::Value::Object(editor) = sections
        .entry("editor")
        .or_insert_with(|| z::serde_json::Value::Object(z::serde_json::Map::new()))
    else {
        return settings;
    };

    // TypeScript applies these raw editor preferences before the language sections.
    editor
        .entry("includeInlayParameterNameHints")
        .or_insert_with(|| "all".into());
    for key in [
        "includeInlayEnumMemberValueHints",
        "includeInlayFunctionLikeReturnTypeHints",
        "includeInlayFunctionParameterTypeHints",
        "includeInlayPropertyDeclarationTypeHints",
        "includeInlayVariableTypeHints",
        "referencesCodeLensEnabled",
        "implementationsCodeLensEnabled",
        "validateEnabled",
        "includeCompletionsForImportStatements",
        "includeCompletionsForModuleExports",
        "autoClosingTags",
        "formatEnabled",
    ] {
        editor
            .entry(key)
            .or_insert(z::serde_json::Value::Bool(true));
    }
    let effective_tab_size = editor
        .get("tabSize")
        .filter(|size| size.is_number())
        .cloned()
        .or_else(|| tab_size.map(Into::into));
    if let Some(tab_size) = effective_tab_size {
        editor
            .entry("tabSize")
            .or_insert_with(|| tab_size.clone());
        editor
            .entry("indentSize")
            .or_insert(tab_size);
    }
    settings
}

#[cfg(test)]
mod tests {
    use zed_extension_api as z;

    #[test]
    fn enables_server_features_without_a_zed_tab_width() {
        let settings = super::with_editor_defaults(None, None);

        assert_eq!(
            settings,
            z::serde_json::json!({"editor": {
                "includeInlayParameterNameHints": "all",
                "includeInlayEnumMemberValueHints": true,
                "includeInlayFunctionLikeReturnTypeHints": true,
                "includeInlayFunctionParameterTypeHints": true,
                "includeInlayPropertyDeclarationTypeHints": true,
                "includeInlayVariableTypeHints": true,
                "referencesCodeLensEnabled": true,
                "implementationsCodeLensEnabled": true,
                "validateEnabled": true,
                "includeCompletionsForImportStatements": true,
                "includeCompletionsForModuleExports": true,
                "autoClosingTags": true,
                "formatEnabled": true,
            }}),
        );
    }

    #[test]
    fn uses_zed_tab_width_as_the_typescript_indentation_default() {
        let settings = super::with_editor_defaults(None, Some(8));

        assert_eq!(settings["editor"]["tabSize"], 8);
        assert_eq!(settings["editor"]["indentSize"], 8);
    }

    #[test]
    fn uses_explicit_tab_size_for_the_missing_indent_size() {
        for (tab_size, zed_tab_size) in [
            (z::serde_json::json!(8), Some(2)),
            (z::serde_json::json!(8.0), Some(2)),
            (z::serde_json::json!(8), None),
        ] {
            let settings = z::serde_json::json!({"editor": {"tabSize": tab_size}});
            let configuration = super::with_editor_defaults(Some(settings), zed_tab_size);

            assert_eq!(
                configuration["editor"]["tabSize"],
                tab_size
            );
            assert_eq!(
                configuration["editor"]["indentSize"],
                tab_size
            );
        }
    }

    #[test]
    fn fills_missing_editor_defaults_without_overwriting_server_settings() {
        let settings = z::serde_json::json!({
            "editor": {
                "tabSize": 8,
                "indentSize": 4,
                "convertTabsToSpaces": false,
                "includeInlayParameterNameHints": "none",
                "includeInlayEnumMemberValueHints": false,
                "referencesCodeLensEnabled": false,
                "validateEnabled": false,
            },
            "javascript": {"format": {"semicolons": "remove"}},
            "typescript": {"format": {"indentSize": 4}, "inlayHints": {"variableTypes": {"enabled": false}}},
            "js/ts": {
                "implementationsCodeLens": {"enabled": false},
                "suggest": {"autoImports": false},
                "format": {"enabled": false},
            },
        });

        let configuration = super::with_editor_defaults(Some(settings.clone()), Some(2));
        let editor = &configuration["editor"];

        assert_eq!(editor["tabSize"], 8);
        assert_eq!(editor["indentSize"], 4);
        assert_eq!(editor["convertTabsToSpaces"], false);
        assert_eq!(
            editor["includeInlayParameterNameHints"],
            "none"
        );
        assert_eq!(
            editor["includeInlayEnumMemberValueHints"],
            false
        );
        assert_eq!(
            editor["includeInlayVariableTypeHints"],
            true
        );
        assert_eq!(
            editor["referencesCodeLensEnabled"],
            false
        );
        assert_eq!(editor["validateEnabled"], false);
        for section in ["javascript", "typescript", "js/ts"] {
            assert_eq!(
                configuration[section],
                settings[section]
            );
        }
    }

    #[test]
    fn preserves_a_non_object_workspace_configuration() {
        let configuration = super::with_editor_defaults(
            Some(z::serde_json::json!(false)),
            Some(2),
        );

        assert_eq!(
            configuration,
            z::serde_json::json!(false)
        );
    }

    #[test]
    fn preserves_an_explicitly_null_editor_configuration() {
        let settings =
            z::serde_json::json!({"editor": null, "typescript": {"format": {"indentSize": 4}}});

        let configuration = super::with_editor_defaults(Some(settings), Some(2));

        assert_eq!(
            configuration,
            z::serde_json::json!({"editor": null, "typescript": {"format": {"indentSize": 4}}}),
        );
    }
}
