//! `scene@1.0.0` is appended: module objects as a 3D scene; only `nodes` is required.
//! Pattern: Projection – the catalog names the channels, the module maps its fields onto them.

use fs_kernel_interfaces::forms::{self, Art};

#[test]
fn scene_has_its_channels_and_only_nodes_is_required() {
    let scene = forms::find_key("scene@1.0.0").expect("scene@1.0.0 is in the catalog");
    let expected = [
        ("nodes", Art::Records),
        ("name", Art::Text),
        ("label", Art::Text),
        ("kind", Art::Text),
        ("model", Art::Reference),
        ("generator", Art::Text),
        ("recipe", Art::Text),
        ("shape-form", Art::Text),
        ("shape-size", Art::Text),
        ("color", Art::Text),
        ("place", Art::Text),
        ("body", Art::Text),
        ("clip", Art::Text),
        ("background", Art::Text),
        ("ambient", Art::Number),
        ("camera-control", Art::Text),
        ("camera-yfov", Art::Number),
        ("light-type", Art::Text),
        ("light-intensity", Art::Number),
        ("light-color", Art::Text),
    ];
    assert_eq!(scene.channels.len(), expected.len());
    for (name, art) in expected {
        let c = scene.channel(name).expect(name);
        assert_eq!(c.arts, [art], "{name}");
        assert_eq!(c.required, name == "nodes", "{name}");
        let min = u32::from(name == "nodes");
        assert_eq!((c.count.min, c.count.max), (min, Some(1)), "{name}");
    }
}
