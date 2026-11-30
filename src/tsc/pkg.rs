use zed_extension_api as z;

pub(super) struct TypescriptPackage {
    name: String,
    manifest_path: std::path::PathBuf,
    binary_path: std::path::PathBuf,
}

impl TypescriptPackage {
    pub(super) fn new() -> z::Result<Self> {
        let (os, arch) = z::current_platform();
        let (platform, executable) = match os {
            z::Os::Linux => ("linux", "tsc"),
            z::Os::Mac => ("darwin", "tsc"),
            z::Os::Windows => ("win32", "tsc.exe"),
        };
        let arch = match arch {
            z::Architecture::Aarch64 => "arm64",
            z::Architecture::X8664 => "x64",
            z::Architecture::X86 => {
                return Err("TypeScript 7 requires a 64-bit platform".into());
            }
        };

        let name = format!("@typescript/typescript-{platform}-{arch}");
        let root = std::path::Path::new("node_modules").join(&name);

        Ok(Self {
            name,
            manifest_path: root.join("package.json"),
            binary_path: root.join("lib").join(executable),
        })
    }

    pub(super) fn install(&self, version: &str) -> z::Result<()> {
        z::npm_install_package(&self.name, version)
    }

    pub(super) fn installed_version(&self) -> z::Result<Option<std::string::String>> {
        z::npm_package_installed_version(&self.name)
    }

    pub(super) fn latest_version(&self) -> z::Result<std::string::String> {
        z::npm_package_latest_version(&self.name)
    }

    pub(super) fn binary_path(&self) -> &std::path::Path {
        self.binary_path.as_path()
    }
}
