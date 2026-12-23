//! How a request came in: the `Caller` of a connection.
//!
//! Pattern: State (open for origins without a living caller). The facts of a living connection are the ONE measured type of the way port.

/// The facts the system measured on a connection cannot be made up: the old struct variant is gone, and `fs_kernel_os::link::Caller::new` is not public
/// (a test makes one with the feature `fake` of the way port; `tests/caller_sealed.rs` checks that no release tree has it):
///
/// ```compile_fail,E0559
/// fn forge() -> fs_kernel_interfaces::module::Caller {
///     fs_kernel_interfaces::module::Caller::Connection {
///         system_id: "0".into(),
///         system_name: None,
///     }
/// }
/// ```
///
/// ```compile_fail,E0624
/// fn forge() -> fs_kernel_interfaces::module::Caller {
///     fs_kernel_interfaces::module::Caller::Connection(fs_kernel_os::link::Caller::new("0", None))
/// }
/// ```
///
/// Pattern: State - how the request came in; open for origins without a living caller.
/// Deviation: no branch "from the server" as the only source of rights; a server is just another participant (user 65, mesh).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Caller {
    /// A living connection; the system says who (the transport measures uid/SID, pid, image: `fs_kernel_os::link::Caller`, the ONE type). Nobody outside the
    /// transport can make one up: `fs_kernel_os::link::Caller::new` is not public, a test makes one with the feature `fake`.
    Connection(fs_kernel_os::link::Caller),
    // Appended later, not now: Token { issuer, subject } (OIDC), Imported { origin, via } (S1 E4), Signed { by, key } (mesh, 0067).
}
