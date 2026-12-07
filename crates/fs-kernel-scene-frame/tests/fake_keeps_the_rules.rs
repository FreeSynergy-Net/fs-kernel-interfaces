//! The fake source keeps every rule of the contract; the same loop is the test of every real source.

use fs_kernel_scene_frame::FrameSink;
use fs_kernel_scene_frame::conformance::source_rules;
use fs_kernel_scene_frame::fake::{FakeMemory, FakeSink, FakeSource};

#[test]
fn fake_source_keeps_every_rule() {
    let accepted = FakeSink::default().imports();
    for rule in source_rules().iter() {
        let mut source = FakeSource::new(FakeMemory::default());
        assert_eq!(
            rule.check(&mut source, &accepted),
            Ok(()),
            "rule {}",
            rule.key()
        );
    }
}
