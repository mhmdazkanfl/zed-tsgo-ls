use std::fs;
use std::io::{self, Write as _};
use std::path::Path;

use zed_extension_api as z;

const SCRIPT_NAME: &str = "tsgo-highlight-proxy.cjs";
const SCRIPT_START: &str = r#"
const [binary, args, worktree] = JSON.parse(process.env.ZED_TSGO_PROXY_CONFIG);
delete process.env.ZED_TSGO_PROXY_CONFIG;
delete process.env.ZED_TSGO_PROXY_NODE;
let cwd;
if (worktree != null) {
    const stat = require("node:fs").statSync(worktree, { throwIfNoEntry: false });
    cwd = stat?.isDirectory() ? worktree : require("node:path").dirname(worktree);
}
run(binary, args, cwd);
"#;

const UNIX_LAUNCHER: &str = concat!(
    "#!/bin/sh\n",
    "exec \"$ZED_TSGO_PROXY_NODE\" -- \"${0%/*}/tsgo-highlight-proxy.cjs\"\n",
);
const WINDOWS_LAUNCHER: &str = concat!(
    "@echo off\r\n",
    "setlocal DisableDelayedExpansion\r\n",
    "\"%ZED_TSGO_PROXY_NODE%\" -- \"%~dp0tsgo-highlight-proxy.cjs\"\r\n",
    "exit /b %errorlevel%\r\n",
);

pub(super) fn install(os: z::Os) -> z::Result<&'static str> {
    // Use Zed's relative WASI preopen for file I/O, including on Windows.
    install_files(Path::new("."), os, |path| {
        z::make_file_executable(&path.to_string_lossy()).map_err(io::Error::other)
    })
    .map_err(|error| format!("Failed to install the document highlight proxy launcher: {error}"))
}

fn install_files(
    directory: &Path,
    os: z::Os,
    make_executable: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<&'static str> {
    let script = [super::PROXY, SCRIPT_START].concat();
    write_if_changed(
        directory,
        SCRIPT_NAME,
        script.as_bytes(),
        |_| Ok(()),
    )?;

    let (name, contents) = match os {
        z::Os::Linux | z::Os::Mac => ("tsgo-highlight-proxy.sh", UNIX_LAUNCHER),
        z::Os::Windows => (
            "tsgo-highlight-proxy.cmd",
            WINDOWS_LAUNCHER,
        ),
    };
    write_if_changed(
        directory,
        name,
        contents.as_bytes(),
        make_executable,
    )?;
    Ok(name)
}

fn write_if_changed(
    directory: &Path,
    name: &str,
    contents: &[u8],
    prepare: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let destination = directory.join(name);
    if fs::read(&destination).is_ok_and(|existing| existing == contents) {
        return prepare(&destination);
    }

    let (path, mut file) = loop {
        let path = directory.join(format!(
            ".{name}.{:016x}.tmp",
            fastrand::u64(..)
        ));
        match fs::File::create_new(&path) {
            Ok(file) => break (path, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };
    let written = file.write_all(contents);
    drop(file);
    let result = written
        .and_then(|()| prepare(&path))
        .and_then(|()| fs::rename(&path, destination));
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{SCRIPT_NAME, install_files};
    use std::fs;

    #[test]
    fn refreshes_the_proxy_script_and_installs_the_platform_launcher() {
        for (platform, filename) in [
            (
                zed_extension_api::Os::Linux,
                "tsgo-highlight-proxy.sh",
            ),
            (
                zed_extension_api::Os::Mac,
                "tsgo-highlight-proxy.sh",
            ),
            (
                zed_extension_api::Os::Windows,
                "tsgo-highlight-proxy.cmd",
            ),
        ] {
            let directory = tempfile::tempdir().unwrap();
            let script = directory.path().join(SCRIPT_NAME);
            fs::write(&script, "stale script").unwrap();

            let installed = install_files(directory.path(), platform, |launcher| {
                assert!(fs::read_to_string(launcher)?.contains(SCRIPT_NAME));
                Ok(())
            })
            .unwrap();

            assert_eq!(installed, filename);
            assert!(
                directory
                    .path()
                    .join(installed)
                    .is_file()
            );
            assert!(
                fs::read_to_string(script)
                    .unwrap()
                    .starts_with(super::super::PROXY)
            );
        }
    }
}
