use zed_extension_api as z;

pub(super) fn take_args(binary: Option<&mut z::settings::CommandSettings>) -> Vec<String> {
    binary
        .and_then(|binary| binary.arguments.take())
        .unwrap_or_else(|| vec!["--lsp".into(), "--stdio".into()])
}

pub(super) fn take_env(binary: Option<&mut z::settings::CommandSettings>) -> Vec<(String, String)> {
    binary
        .and_then(|binary| binary.env.take())
        .map_or_else(Vec::new, |env| env.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use zed_extension_api as z;

    #[test]
    fn args_default_when_missing() {
        let mut binary = z::settings::CommandSettings {
            path: None,
            arguments: None,
            env: None,
        };
        let default_args = ["--lsp", "--stdio"];

        assert_eq!(super::take_args(None), default_args);
        assert_eq!(super::take_args(Some(&mut binary)), default_args);
    }

    #[test]
    fn args_preserve_explicit_values() {
        let mut binary = z::settings::CommandSettings {
            path: None,
            arguments: Some(Vec::new()),
            env: Some(Default::default()),
        };

        assert!(super::take_args(Some(&mut binary)).is_empty());

        binary.arguments = Some(vec!["--stdio".into(), "--lsp".into()]);
        assert_eq!(super::take_args(Some(&mut binary)), ["--stdio", "--lsp"]);
        assert!(binary.arguments.is_none());
        assert_eq!(binary.env, Some(Default::default()));
    }

    #[test]
    fn env_is_unallocated_when_missing() {
        let mut binary = z::settings::CommandSettings {
            path: None,
            arguments: None,
            env: None,
        };

        assert_eq!(super::take_env(None).capacity(), 0);
        assert_eq!(super::take_env(Some(&mut binary)).capacity(), 0);
    }

    #[test]
    fn env_returns_empty_for_an_explicitly_empty_map() {
        let mut binary = z::settings::CommandSettings {
            path: None,
            arguments: None,
            env: Some(Default::default()),
        };

        assert!(super::take_env(Some(&mut binary)).is_empty());
    }

    #[test]
    fn env_returns_configured_entries() {
        let expected = [
            (String::from("GOMAXPROCS"), String::from("2")),
            (String::from("GOTRACEBACK"), String::from("all")),
        ];
        let arguments = vec![String::from("--lsp")];
        let mut binary = z::settings::CommandSettings {
            path: None,
            arguments: Some(arguments.clone()),
            env: Some(expected.clone().into()),
        };

        let mut env = super::take_env(Some(&mut binary));
        env.sort_unstable();
        assert_eq!(env, expected);
        assert!(binary.env.is_none());
        assert_eq!(binary.arguments, Some(arguments));
    }
}
