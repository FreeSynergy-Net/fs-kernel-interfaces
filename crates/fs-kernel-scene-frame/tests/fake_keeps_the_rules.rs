//! The fake source keeps every rule of the contract; the same loop is the test of every real source.

use fs_kernel_scene_frame::conformance::source_rules;
use fs_kernel_scene_frame::fake::{FakeMemory, FakeSink, FakeSource};
use fs_kernel_scene_frame::{
    FrameError, FrameSink, FrameSize, FrameSource, FrameSpec, PixelFormat,
};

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

#[test]
fn fake_source_refuses_a_side_above_its_cap() {
    let accepted = FakeSink::default().imports();
    for (width, height) in [(16_385, 1), (1, 16_385)] {
        let spec = FrameSpec {
            size: FrameSize { width, height },
            format: PixelFormat::Rgba8UnormSrgb,
            scale_milli: 1000,
            alpha: false,
        };
        let opened = FakeSource::new(FakeMemory::default()).open(&spec, &accepted);
        assert!(
            matches!(opened, Err(FrameError::Unsupported { .. })),
            "{width}x{height} gave {opened:?}"
        );
    }
}
