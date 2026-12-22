//! The host samples of the kit.
//!
//! Pattern: Value Object (test data) - the machines K3 asks: a family repo says which sample picks which family.

use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::Host;
use fs_kernel_types::contract_name::CheckedName;

use crate::ProfileName;

/// Pattern: Value Object - a named sample machine.
#[derive(Clone, Debug)]
pub struct HostSample {
    /// The name of the sample (`fedora`, `rocky` ...).
    pub name: ProfileName,
    /// The machine.
    pub host: Host,
}

fn sample(name: &str, triplet: &str, id: Option<&str>, like: Option<&str>) -> HostSample {
    let mut facts = Vec::new();
    if let Some(id) = id {
        facts.push(Value::new(crate::FACT_ID, id));
    }
    if let Some(like) = like {
        facts.push(Value::new(crate::FACT_ID_LIKE, like));
    }
    HostSample {
        name: ProfileName::parse(name).expect("a sample name is a valid name"),
        host: Host::new(triplet, facts),
    }
}

/// Fedora, Rocky (a profile), Debian, Ubuntu (a profile), Windows, macOS, FreeBSD and an unknown system.
#[must_use]
pub fn samples() -> Vec<HostSample> {
    let linux = "x86_64-unknown-linux-gnu";
    vec![
        sample("fedora", linux, Some("fedora"), None),
        sample("rocky", linux, Some("rocky"), Some("rhel centos fedora")),
        sample("debian", linux, Some("debian"), None),
        sample("ubuntu", linux, Some("ubuntu"), Some("debian")),
        sample("windows", "x86_64-pc-windows-msvc", None, None),
        sample("macos", "aarch64-apple-darwin", None, None),
        sample("freebsd", "x86_64-unknown-freebsd", Some("freebsd"), None),
        sample("unknown", "riscv64-unknown-none", None, None),
    ]
}
