pub(crate) mod lsp_settings;

mod pkg;
mod proxy;

use zed_extension_api as z;

pub(super) fn command(
    language_server_id: &z::LanguageServerId,
    worktree: &z::Worktree,
) -> z::Result<z::Command> {
    z::set_language_server_installation_status(
        language_server_id,
        &z::LanguageServerInstallationStatus::CheckingForUpdate,
    );

    let pkg = pkg::TypescriptPackage::new()?;
    let installed_version = pkg.installed_version()?;
    let latest_version = pkg.latest_version()?;
    let needs_install = match installed_version.as_deref() {
        Some(version) => check_update(version, &latest_version)?,
        None => true,
    };

    if needs_install {
        z::set_language_server_installation_status(
            language_server_id,
            &z::LanguageServerInstallationStatus::Downloading,
        );

        install_package(&pkg, &latest_version).inspect_err(|err| {
            z::set_language_server_installation_status(
                language_server_id,
                &z::LanguageServerInstallationStatus::Failed(err.to_owned()),
            );
        })?;
    }

    z::set_language_server_installation_status(
        language_server_id,
        &z::LanguageServerInstallationStatus::None,
    );

    let mut lsp_settings =
        z::settings::LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;

    let command = z::Command {
        command: pkg.binary_path().to_string_lossy().to_string(),
        args: lsp_settings::binary::take_args(lsp_settings.binary.as_mut()),
        env: lsp_settings::binary::take_env(lsp_settings.binary.as_mut()),
    };

    // proxy::wrap(&command);

    Ok(command)
}

fn check_update(installed_version: &str, latest_version: &str) -> z::Result<bool> {
    let installed_version = semver::Version::parse(installed_version)
        .map_err(|err| format!("Invalid installed TypeScript version: {err}"))?;
    let Some(latest_version) = parse_supported_version(latest_version)? else {
        return Ok(false);
    };

    Ok(latest_version.cmp_precedence(&installed_version).is_gt())
}

fn install_package(pkg: &pkg::TypescriptPackage, latest_version: &str) -> z::Result<String> {
    if parse_supported_version(latest_version)?.is_none() {
        return Err(format!(
            "Cannot install TypeScript {latest_version}. A stable version 7.0.0 or later is required."
        ));
    }

    pkg.install(latest_version)?;
    pkg.installed_version()?
        .ok_or_else(|| "Failed to install typescript package".to_string())
}

fn parse_supported_version(version: &str) -> z::Result<Option<semver::Version>> {
    let version = semver::Version::parse(version)
        .map_err(|err| format!("Invalid latest TypeScript version: {err}"))?;

    Ok((version.major >= 7 && version.pre.is_empty()).then_some(version))
}
