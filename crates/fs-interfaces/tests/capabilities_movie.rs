//! The capability list (ADR 0068): the movie module's topic and command keys are on it (own file: tests/capabilities.rs is at the file-size limit).
use fs_kernel_interfaces::capabilities;

#[test]
fn the_movie_commands_are_on_the_list_as_stable() {
    for key in ["movie", "movie.list", "movie.get", "movie.open"] {
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}
