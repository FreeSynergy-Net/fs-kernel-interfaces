//! `Value` of `formsource.capnp` carries `textMap @2` (`LangText`, appended only): all languages of a name the system gave.
//! Pattern: Specification of the wire rule "append only, read tolerantly". Round trip (none, one, several languages), an old
//! reader that ignores the list, and old bytes read by the new reader.

use fs_kernel_interfaces::formsource_capnp::value;

#[path = "compat/formsource_v0_0_32_capnp.rs"]
#[allow(clippy::all, clippy::pedantic, unused_parens, dead_code, missing_docs)]
mod formsource_capnp;
#[allow(unused_imports)]
use fs_kernel_interfaces::common_capnp;

const NAMES: [(&str, &str); 3] = [("en", "Calendar"), ("de", "Kalender"), ("fr", "Agenda")];

fn write(names: &[(&str, &str)]) -> Vec<u8> {
    let mut msg = capnp::message::Builder::new_default();
    {
        let mut v = msg.init_root::<value::Builder<'_>>();
        v.set_path("name");
        v.set_text("Calendar");
        if !names.is_empty() {
            let count = u32::try_from(names.len()).unwrap();
            let mut map = v.init_text_map(count);
            for (i, (lang, text)) in (0..).zip(names) {
                let mut l = map.reborrow().get(i);
                l.set_lang(*lang);
                l.set_text(*text);
            }
        }
    }
    capnp::serialize::write_message_to_words(&msg)
}

fn read(bytes: &[u8]) -> capnp::message::Reader<capnp::serialize::OwnedSegments> {
    capnp::serialize::read_message(&mut &bytes[..], capnp::message::ReaderOptions::new()).unwrap()
}

#[test]
fn none_one_and_several_languages_make_the_round_trip() {
    for names in [&NAMES[..0], &NAMES[..1], &NAMES[..]] {
        let msg = read(&write(names));
        let v = msg.get_root::<value::Reader<'_>>().unwrap();
        let back: Vec<(String, String)> = v
            .get_text_map()
            .unwrap()
            .iter()
            .map(|l| {
                (
                    l.get_lang().unwrap().to_string().unwrap(),
                    l.get_text().unwrap().to_string().unwrap(),
                )
            })
            .collect();
        let want: Vec<(String, String)> = names
            .iter()
            .map(|(l, t)| ((*l).into(), (*t).into()))
            .collect();
        assert_eq!(back, want);
        assert_eq!(v.get_text().unwrap().to_str().unwrap(), "Calendar");
    }
}

#[test]
fn an_old_reader_ignores_the_languages_and_still_reads_path_and_text() {
    let msg = read(&write(&NAMES));
    let old = msg
        .get_root::<formsource_capnp::value::Reader<'_>>()
        .unwrap();
    assert_eq!(old.get_path().unwrap().to_str().unwrap(), "name");
    assert_eq!(old.get_text().unwrap().to_str().unwrap(), "Calendar");
}

#[test]
fn an_old_value_has_no_languages() {
    let mut msg = capnp::message::Builder::new_default();
    {
        let mut v = msg.init_root::<formsource_capnp::value::Builder<'_>>();
        v.set_path("name");
        v.set_text("My calendar");
    }
    let msg = read(&capnp::serialize::write_message_to_words(&msg));
    let v = msg.get_root::<value::Reader<'_>>().unwrap();
    assert_eq!(v.get_text_map().unwrap().len(), 0);
    assert_eq!(v.get_text().unwrap().to_str().unwrap(), "My calendar");
}

#[test]
fn the_rust_value_starts_without_a_text_map() {
    let value = fs_kernel_interfaces::module::Value::new("kind", "Holiday");
    assert_eq!(value.text_map, fs_kernel_types::Line::default());
    assert_eq!(
        value.text_map,
        fs_kernel_interfaces::module::Value::default().text_map
    );
}
