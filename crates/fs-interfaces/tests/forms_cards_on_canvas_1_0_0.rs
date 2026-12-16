//! `cards-on-canvas@1.0.0`: the form the block `canvas` binds (channel names of fs-components-canvas).
use fs_kernel_interfaces::forms;

#[test]
fn an_item_needs_its_place_and_every_command_is_optional() {
    let form = forms::find_key("cards-on-canvas@1.0.0").unwrap();
    let required: Vec<&str> = form
        .channels
        .iter()
        .filter(|c| c.required)
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(required, ["items", "x", "y", "width", "height", "label"]);
    for name in [
        "links",
        "from-anchor",
        "to-anchor",
        "move",
        "connect",
        "create",
    ] {
        assert!(form.channel(name).is_some(), "{name}");
    }
}
