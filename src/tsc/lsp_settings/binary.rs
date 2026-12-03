use zed_extension_api as z;

pub(in crate::tsc) fn take_args(binary: Option<&mut z::settings::CommandSettings>) -> Vec<String> {
    binary
        .and_then(|binary| binary.arguments.take())
        .unwrap_or_else(|| vec!["--lsp".into(), "--stdio".into()])
}

// Zed merges the command's environment into the shell environment, then applies
// binary.env. User values win on duplicate keys, and an empty map adds nothing.
pub(in crate::tsc) fn take_env(
    binary: Option<&mut z::settings::CommandSettings>,
) -> Vec<(String, String)> {
    binary
        .and_then(|binary| binary.env.take())
        .map_or_else(Vec::new, |env| env.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use zed_extension_api as z;

    fn binary_settings() -> z::settings::CommandSettings {
        z::settings::CommandSettings {
            path: None,
            arguments: None,
            env: None,
        }
    }

    #[test]
    fn default_arguments_are_used_without_binary_settings() {
        let arguments = super::take_args(None);

        assert_eq!(arguments, ["--lsp", "--stdio"]);
    }

    #[test]
    fn default_arguments_are_used_when_arguments_are_omitted() {
        let mut binary = binary_settings();

        let arguments = super::take_args(Some(&mut binary));

        assert_eq!(arguments, ["--lsp", "--stdio"]);
    }

    #[test]
    fn an_explicit_empty_argument_list_suppresses_defaults() {
        let mut binary = z::settings::CommandSettings {
            arguments: Some(Vec::new()),
            ..binary_settings()
        };

        let arguments = super::take_args(Some(&mut binary));

        assert_eq!(arguments, Vec::<String>::new());
    }

    #[test]
    fn custom_arguments_are_forwarded_in_configured_order() {
        let mut binary = z::settings::CommandSettings {
            arguments: Some(vec!["--stdio".into(), "--lsp".into(), "--trace".into()]),
            ..binary_settings()
        };

        let arguments = super::take_args(Some(&mut binary));

        assert_eq!(arguments, ["--stdio", "--lsp", "--trace"]);
    }

    #[test]
    fn no_environment_overrides_are_added_without_binary_settings() {
        let environment = super::take_env(None);

        assert_eq!(environment, Vec::<(String, String)>::new());
    }

    #[test]
    fn no_environment_overrides_are_added_when_environment_is_omitted() {
        let mut binary = binary_settings();

        let environment = super::take_env(Some(&mut binary));

        assert_eq!(environment, Vec::<(String, String)>::new());
    }

    #[test]
    fn an_explicit_empty_environment_adds_no_overrides() {
        let mut binary = z::settings::CommandSettings {
            env: Some(std::collections::HashMap::new()),
            ..binary_settings()
        };

        let environment = super::take_env(Some(&mut binary));

        assert_eq!(environment, Vec::<(String, String)>::new());
    }

    #[test]
    fn configured_environment_variables_are_forwarded() {
        let variables = [
            (String::from("GOMAXPROCS"), String::from("2")),
            (String::from("GOTRACEBACK"), String::from("all")),
        ];
        let mut binary = z::settings::CommandSettings {
            env: Some(variables.clone().into()),
            ..binary_settings()
        };

        let mut environment = super::take_env(Some(&mut binary));

        environment.sort_unstable();
        assert_eq!(environment, variables);
    }
}
