//! The capability list (ADR 0068): the recipe module's topic and command keys are on it (own file: tests/capabilities.rs is at the file-size limit).
use fs_kernel_interfaces::capabilities::{self, name};

#[test]
fn the_recipe_commands_are_on_the_list_as_stable() {
    assert!(capabilities::is_known("recipe"));
    for (constant, key) in [
        (name::RECIPE_LIST, "recipe.list"),
        (name::RECIPE_GET, "recipe.get"),
        (name::RECIPE_SCALE, "recipe.scale"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}
