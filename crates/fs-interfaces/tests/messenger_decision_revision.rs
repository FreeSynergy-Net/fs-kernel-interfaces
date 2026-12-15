//! `ToolCallDecision.revision @5` (0.7.2, additive): the revision of the call the person saw when answering.
//!
//! Pattern: none (tests). Red when the field changes its number, its default, or disturbs the five fields before it.

use fs_kernel_interfaces::messenger_capnp::tool_call_decision;

fn bytes(revision: Option<u64>) -> Vec<u8> {
    let mut msg = capnp::message::Builder::new_default();
    {
        let mut d = msg.init_root::<tool_call_decision::Builder<'_>>();
        d.set_tool_call("call-1");
        d.set_option("allow-once");
        d.set_arguments_digest(&[7; 32]);
        d.set_proof(&[9; 64]);
        d.set_signer("https://example.org/person/1");
        if let Some(revision) = revision {
            d.set_revision(revision);
        }
    }
    capnp::serialize::write_message_to_words(&msg)
}

fn read(bytes: &[u8]) -> capnp::message::Reader<capnp::serialize::OwnedSegments> {
    capnp::serialize::read_message(&mut &bytes[..], capnp::message::ReaderOptions::new())
        .expect("a message")
}

#[test]
fn the_revision_roundtrips_and_the_first_five_fields_are_untouched() {
    let reader = read(&bytes(Some(41)));
    let d = reader.get_root::<tool_call_decision::Reader<'_>>().unwrap();
    assert_eq!(d.get_revision(), 41);
    assert_eq!(d.get_tool_call().unwrap().to_str().unwrap(), "call-1");
    assert_eq!(d.get_option().unwrap().to_str().unwrap(), "allow-once");
    assert_eq!(d.get_arguments_digest().unwrap(), &[7; 32][..]);
    assert_eq!(d.get_proof().unwrap(), &[9; 64][..]);
    assert_eq!(
        d.get_signer().unwrap().to_str().unwrap(),
        "https://example.org/person/1"
    );
}

#[test]
fn an_answer_that_never_set_the_revision_reads_zero_not_known() {
    let reader = read(&bytes(None));
    let d = reader.get_root::<tool_call_decision::Reader<'_>>().unwrap();
    assert_eq!(d.get_revision(), 0);
}
