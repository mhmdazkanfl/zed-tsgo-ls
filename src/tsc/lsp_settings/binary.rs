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
