//! The names of this contract.
//!
//! Pattern: Value Object - parsed once at the edge (parse, don't validate), then an object; the spelling is the one of
//! `plain_name`.

use crate::plain_name::plain_name;

plain_name! {
    /// Pattern: Value Object - a family's name: 1 to 64 of `a-z 0-9 -` (`os`, `unix`, `linux`, `linux-fedora`, `windows`).
    FamilyName
}

plain_name! {
    /// Pattern: Value Object - a package system's name (`rpm`, `deb`, `msi`, `own-files`).
    PackageSystemName
}

plain_name! {
    /// Pattern: Value Object - a distro's word as `os-release` writes it (`fedora`, `rocky`, `ubuntu`).
    DistroWord
}

plain_name! {
    /// Pattern: Value Object - the name of a distro profile (`rocky`, `ubuntu`).
    ProfileName
}
