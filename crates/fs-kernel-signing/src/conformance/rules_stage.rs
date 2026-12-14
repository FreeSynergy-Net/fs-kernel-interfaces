//! `Stage`: hands out only what was put in, under the hash of its proof, and says the same for every unknown hash.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use std::sync::Arc;

use super::cx::Cx;
use crate::{Digest, Staged};

pub(super) fn rules(cx: &mut Cx<'_>) {
    let unknown = Digest::of(b"zzconf stage: nothing waits under this hash");
    let empty = cx.fx.stage();
    cx.expect(
        empty.staged(&unknown).is_none(),
        "stage: an empty stage has nothing under any hash",
        String::new,
    );
    let (a, b) = (
        b"zzconf stage: first package".to_vec(),
        b"zzconf stage: second package".to_vec(),
    );
    let (Some(first), Some(second)) = (staged(cx, &a), staged(cx, &b)) else {
        return;
    };
    let Some(stage) = cx
        .fx
        .stage_holding(&[Arc::clone(&first), Arc::clone(&second)])
    else {
        cx.skip("stage: the fixture cannot fill a stage");
        return;
    };
    for (own, bytes) in [(&first, &a), (&second, &b)] {
        let asked = own.verified().digest();
        let rule = "stage: what waits is found under the hash of its proof, with its bytes";
        match stage.staged(asked) {
            Some(found) => cx.expect(
                found.verified().digest() == asked && found.bytes() == &bytes[..],
                rule,
                || format!("asked {asked}, got {}", found.verified().digest()),
            ),
            None => cx.fail(rule, "nothing was found"),
        }
    }
    let rule = "stage: nothing is ever handed out under the hash of another proof";
    for asked in [
        first.verified().digest(),
        second.verified().digest(),
        &unknown,
    ] {
        if let Some(found) = stage.staged(asked) {
            cx.expect(found.verified().digest() == asked, rule, || {
                format!("asked {asked}")
            });
        }
    }
    cx.expect(
        stage.staged(&unknown).is_none() && cx.fx.stage().staged(&unknown).is_none(),
        "stage: an unknown hash is None, whether or not something else waits",
        String::new,
    );
    let (held, same) = (
        stage.staged(first.verified().digest()),
        stage.staged(first.verified().digest()),
    );
    cx.expect(
        held.is_some() && held.as_ref().map(Arc::as_ptr) == same.as_ref().map(Arc::as_ptr),
        "stage: asking twice gives the same stage entry",
        String::new,
    );
    first.withdraw();
    cx.expect(
        stage
            .staged(first.verified().digest())
            .is_none_or(|s| s.withdrawn()),
        "stage: a withdrawn offer is seen as withdrawn by whoever asks later",
        String::new,
    );
}

/// A `Staged` of `bytes`, proved by a real verification of the fixture's verifier and signer.
fn staged(cx: &mut Cx<'_>, bytes: &[u8]) -> Option<Arc<Staged>> {
    let key = cx.fx.key();
    let signed = cx.signed(bytes, &key, "stage")?;
    let proof = cx.verify_signed(&signed, "stage: setup, verify")?;
    match proof {
        Ok(verified) => match Staged::new(verified, bytes.to_vec()) {
            Ok(staged) => Some(Arc::new(staged)),
            Err(e) => {
                cx.fail("stage: setup, stage the proved bytes", &e.to_string());
                None
            }
        },
        Err(e) => {
            cx.fail("stage: setup, verify", &format!("{e:?}"));
            None
        }
    }
}
