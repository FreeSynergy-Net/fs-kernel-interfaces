//! The readiness report of the tasks contract roundtrips every state.

#[test]
fn readiness_report_roundtrips_every_state() {
    use fs_kernel_interfaces::tasks_capnp::{Readiness, readiness_report};
    for state in [
        Readiness::Ready,
        Readiness::Blocked,
        Readiness::Done,
        Readiness::Unknown,
        Readiness::DependencyCancelled,
        Readiness::Conflict,
    ] {
        let mut msg = capnp::message::Builder::new_default();
        {
            let mut reader = msg.init_root::<readiness_report::Builder<'_>>();
            reader.set_readiness(state);
            let mut by = reader.init_by(2);
            by.set(0, "a");
            by.set(1, "b");
        }
        let reader = msg
            .get_root_as_reader::<readiness_report::Reader<'_>>()
            .unwrap();
        assert_eq!(reader.get_readiness().unwrap(), state);
        assert_eq!(reader.get_by().unwrap().len(), 2);
    }
}
