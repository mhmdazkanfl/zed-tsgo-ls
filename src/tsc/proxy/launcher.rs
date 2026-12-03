use zed_extension_api as z;

const PROXY: &[u8] = include_bytes!("tsgo-proxy.cjs");
const HIGHLIGHT_FIX: &[u8] = include_bytes!("highlight.cjs");

const UNIX_LAUNCHER: &[u8] = include_bytes!("tsgo-proxy.sh");
const WINDOWS_LAUNCHER: &[u8] = include_bytes!("tsgo-proxy.cmd");

enum Permissions {
    Default,
    Executable,
}

impl Permissions {
    fn apply(self, path: &std::path::Path) -> std::io::Result<()> {
        match self {
            Self::Default => Ok(()),
            Self::Executable => {
                z::make_file_executable(&path.to_string_lossy()).map_err(std::io::Error::other)
            }
        }
    }
}

pub(super) fn install(os: z::Os) -> std::io::Result<&'static str> {
    // Use Zed's relative WASI preopen for file I/O, including on Windows.
    let directory = std::path::Path::new(".");
    write_if_changed(
        directory,
        "highlight.cjs",
        HIGHLIGHT_FIX,
        Permissions::Default,
    )?;
    write_if_changed(directory, "tsgo-proxy.cjs", PROXY, Permissions::Default)?;

    let (name, contents) = match os {
        z::Os::Linux | z::Os::Mac => ("tsgo-proxy.sh", UNIX_LAUNCHER),
        z::Os::Windows => ("tsgo-proxy.cmd", WINDOWS_LAUNCHER),
    };
    write_if_changed(directory, name, contents, Permissions::Executable)?;
    Ok(name)
}

fn write_if_changed(
    directory: &std::path::Path,
    name: &str,
    contents: &[u8],
    permissions: Permissions,
) -> std::io::Result<()> {
    let destination = directory.join(name);
    if std::fs::read(&destination).is_ok_and(|existing| existing == contents) {
        return permissions.apply(&destination);
    }

    let (temporary_path, mut file) = loop {
        let path = directory.join(format!(".{name}.{:016x}.tmp", fastrand::u64(..)));
        match std::fs::File::create_new(&path) {
            Ok(file) => break (path, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };

    let result = (|| {
        std::io::Write::write_all(&mut file, contents)?;
        drop(file);
        permissions.apply(&temporary_path)?;
        std::fs::rename(&temporary_path, destination)
    })();

    if result.is_err() {
        let _ = std::fs::remove_file(temporary_path);
    }

    result
}
