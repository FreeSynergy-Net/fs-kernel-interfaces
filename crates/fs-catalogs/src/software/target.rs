//! Pattern: Value object (Newtype) – a target is toolchain × architecture × packager, written `linux-gnu+x86_64+deb`.

/// Lower case, digits, `-` and `_`; 1 to 48 characters. The same rule for all three parts.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 48
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

macro_rules! part {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// By name; `None` when it is not lower case, digits, `-`, `_`.
            #[must_use]
            pub fn new(name: &str) -> Option<Self> {
                plain(name).then(|| Self(name.to_owned()))
            }

            /// The name.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

part!(
    /// How the code is compiled and against which system: `linux-gnu`, `linux-musl`, `windows-msvc`, `macos`, `ios`,
    /// `android`, `redox`. Equals the id of a toolchain object in fs-release.
    ToolchainId
);
part!(
    /// The machine architecture: `x86_64`, `aarch64`, `riscv64`; `any` for a package without machine code.
    Arch
);
part!(
    /// How the result is packed: `tar-gz`, `deb`, `rpm`, `msi`, `dmg`, `ipa`. Equals the id of a packager object in fs-release.
    PackagerId
);

/// One target. There is no inheritance between targets and no fourth axis: which toolchains a packager accepts and
/// which signature it needs is said by the packager object, not by this name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TargetId {
    /// Toolchain.
    pub toolchain: ToolchainId,
    /// Architecture.
    pub arch: Arch,
    /// Packager.
    pub packager: PackagerId,
}

impl TargetId {
    /// Parses `<toolchain>+<arch>+<packager>`; `None` for anything else.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('+');
        let id = Self {
            toolchain: ToolchainId::new(parts.next()?)?,
            arch: Arch::new(parts.next()?)?,
            packager: PackagerId::new(parts.next()?)?,
        };
        parts.next().is_none().then_some(id)
    }
}

impl std::fmt::Display for TargetId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}+{}+{}",
            self.toolchain.as_str(),
            self.arch.as_str(),
            self.packager.as_str()
        )
    }
}
