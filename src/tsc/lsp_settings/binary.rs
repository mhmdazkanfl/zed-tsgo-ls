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

    fn parse_settings(json: &str) -> z::settings::LspSettings {
        z::serde_json::from_str(json).expect("valid Zed language server settings")
    }

    #[test]
    fn default_arguments_are_used_without_binary_settings() {
        let mut settings = parse_settings("{}");

        let arguments = super::take_args(settings.binary.as_mut());

        assert_eq!(arguments, ["--lsp", "--stdio"]);
    }

    #[test]
    fn default_arguments_are_used_when_arguments_are_omitted() {
        let mut settings = parse_settings(r#"{"binary":{}}"#);

        let arguments = super::take_args(settings.binary.as_mut());

        assert_eq!(arguments, ["--lsp", "--stdio"]);
    }

    #[test]
    fn an_explicit_empty_argument_list_suppresses_defaults() {
        let mut settings = parse_settings(r#"{"binary":{"arguments":[]}}"#);

        let arguments = super::take_args(settings.binary.as_mut());

        assert_eq!(arguments, Vec::<String>::new());
    }

    #[test]
    fn custom_arguments_are_forwarded_verbatim_in_configured_order() {
        let mut settings = parse_settings(
            r#"{"binary":{"arguments":["--trace","logs/server trace.log","--stdio"]}}"#,
        );

        let arguments = super::take_args(settings.binary.as_mut());

        assert_eq!(arguments, ["--trace", "logs/server trace.log", "--stdio"]);
    }

    #[test]
    fn no_environment_overrides_are_added_without_binary_settings() {
        let mut settings = parse_settings("{}");

        let environment = super::take_env(settings.binary.as_mut());

        assert_eq!(environment, Vec::<(String, String)>::new());
    }

    #[test]
    fn no_environment_overrides_are_added_when_environment_is_omitted() {
        let mut settings = parse_settings(r#"{"binary":{}}"#);

        let environment = super::take_env(settings.binary.as_mut());

        assert_eq!(environment, Vec::<(String, String)>::new());
    }

    #[test]
    fn an_explicit_empty_environment_adds_no_overrides() {
        let mut settings = parse_settings(r#"{"binary":{"env":{}}}"#);

        let environment = super::take_env(settings.binary.as_mut());

        assert_eq!(environment, Vec::<(String, String)>::new());
    }

    #[test]
    fn configured_environment_variables_are_forwarded_including_empty_values() {
        let mut settings =
            parse_settings(r#"{"binary":{"env":{"GOTRACEBACK":"all","GODEBUG":""}}}"#);

        let mut environment = super::take_env(settings.binary.as_mut());

        environment.sort_unstable();
        assert_eq!(
            environment,
            [
                (String::from("GODEBUG"), String::new()),
                (String::from("GOTRACEBACK"), String::from("all")),
            ]
        );
    }

    #[test]
    fn an_empty_argument_list_can_be_used_with_environment_overrides() {
        let mut settings =
            parse_settings(r#"{"binary":{"arguments":[],"env":{"GOMAXPROCS":"2"}}}"#);

        let arguments = super::take_args(settings.binary.as_mut());
        let environment = super::take_env(settings.binary.as_mut());

        assert_eq!(arguments, Vec::<String>::new());
        assert_eq!(
            environment,
            [(String::from("GOMAXPROCS"), String::from("2"))]
        );
    }
}
