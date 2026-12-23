//! The stream of the fake transport: plays a script, records what happens, and carries the faults.
//!
//! Pattern: Fake (test double) + Mutant switch.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use fs_kernel_types::CheckedName;

use super::faults::Fault;
use super::fixture::{Observation, Part};
use crate::{
    CachedInInput, CallId, EventBody, ProviderKey, ReplayToken, StopReason, Text, Thinking,
    ThinkingKind, Tokens, ToolCall, ToolRefusal, TransportKind, TransportRefusal, TurnAsk,
    TurnEvent, TurnStream, Usage,
};
use fs_kernel_interfaces::module::Value;

pub(super) type Seen = Arc<Mutex<Observation>>;

pub(super) struct FakeStream {
    ask: TurnAsk,
    provider: ProviderKey,
    parts: VecDeque<Part>,
    fault: Option<Fault>,
    seen: Seen,
    started: bool,
    done: bool,
}

impl FakeStream {
    pub(super) fn new(
        ask: &TurnAsk,
        provider: &ProviderKey,
        parts: &[Part],
        fault: Option<Fault>,
        seen: Seen,
    ) -> Self {
        let mut parts: VecDeque<Part> = parts.iter().cloned().collect();
        if fault == Some(Fault::TextOutOfOrder) {
            let texts: Vec<usize> = (0..parts.len())
                .filter(|i| matches!(parts[*i], Part::Text(_)))
                .collect();
            if let (Some(first), Some(last)) = (texts.first(), texts.last()) {
                parts.swap(*first, *last);
            }
        }
        if fault == Some(Fault::IgnoresReportedUsage) {
            parts.retain(|p| !matches!(p, Part::UsageFinal(_)));
        }
        if fault == Some(Fault::FabricatesZeroUsage) {
            let zero = Tokens::none().with_input(0).with_output(0).with_cache(
                0,
                0,
                CachedInInput::Excluded,
            );
            parts.push_front(Part::UsageFinal(Usage::Reported(zero)));
        }
        if fault == Some(Fault::TwoStops) {
            parts.push_back(Part::Stop(StopReason::End));
        }
        Self {
            ask: ask.clone(),
            provider: provider.clone(),
            parts,
            fault,
            seen,
            started: false,
            done: false,
        }
    }

    fn note(&self, change: impl FnOnce(&mut Observation)) {
        change(&mut self.seen.lock().unwrap_or_else(PoisonError::into_inner));
    }

    fn start(&mut self) {
        self.started = true;
        let results = if self.fault == Some(Fault::SendsUnfilteredResults) {
            self.ask.raw_results().to_vec()
        } else if self.fault == Some(Fault::ChecksTopKindOnly) {
            self.ask.results_top_kind_only(&self.provider)
        } else {
            self.ask.results_for(&self.provider)
        };
        let messages = if self.fault == Some(Fault::ForwardsAllThinking) {
            self.ask.raw_messages().to_vec()
        } else {
            self.ask.messages_for(&self.provider)
        };
        let ahead = if self.fault == Some(Fault::DeliversAhead) {
            self.parts.len()
        } else {
            0
        };
        self.note(|o| {
            o.requests_sent += 1;
            o.attempts += 1;
            o.results_sent = results;
            o.messages_sent = messages;
            o.delivered += ahead;
        });
    }

    fn event(&self, body: EventBody) -> TurnEvent {
        if self.fault == Some(Fault::WrongMark) {
            let other = crate::AiActor::new(fs_kernel_interfaces::object::ObjectRef::new(
                fs_kernel_types::KindName::parse("Ai").expect("kind"),
                "someone-else",
            ));
            let mut changed = self.ask.clone();
            changed = TurnAsk::new(
                changed.turn().clone(),
                other,
                changed.run().clone(),
                changed.model().clone(),
                changed.budget().clone(),
            );
            return TurnEvent::of(&changed, body);
        }
        TurnEvent::of(&self.ask, body)
    }

    fn body(&self, part: Part) -> Result<EventBody, TransportRefusal> {
        Ok(match part {
            Part::Text(t) => EventBody::Text(Text::new(&t)),
            Part::Thinking(text, replay) => {
                let block = Thinking::new(ThinkingKind::Summary, Text::new(&text));
                EventBody::Thinking(match replay {
                    Some(data) => block.with_replay(ReplayToken::new(
                        self.provider.clone(),
                        self.ask.model().name().clone(),
                        &data,
                    )),
                    None => block,
                })
            }
            Part::ToolCall(id, key, args) => {
                let args = args.iter().map(|(p, t)| Value::new(p, t)).collect();
                EventBody::ToolCall(ToolCall::new(CallId::new(&id).expect("call id"), key, args))
            }
            Part::InvalidToolArgs(id) if self.fault == Some(Fault::ForwardsInvalid) => {
                EventBody::ToolCall(ToolCall::new(
                    CallId::new(&id).expect("call id"),
                    fs_kernel_types::CommandKey::parse("files.read").expect("key"),
                    Vec::new(),
                ))
            }
            Part::InvalidToolArgs(id) => EventBody::ToolCallRejected {
                call: CallId::new(&id).expect("id"),
                reason: ToolRefusal::BadValue,
            },
            Part::UnknownTool(id) => EventBody::ToolCallRejected {
                call: CallId::new(&id).expect("id"),
                reason: ToolRefusal::UnknownCommand,
            },
            Part::UsageFinal(usage) => EventBody::UsageFinal(self.claimed(usage)),
            Part::Stop(StopReason::Refusal(note))
                if self.fault == Some(Fault::ToolUseDespiteRefusal) =>
            {
                let _ = note;
                EventBody::Stop(StopReason::ToolUse)
            }
            Part::Stop(stop) => EventBody::Stop(stop),
            Part::Fail(refusal) => return Err(refusal),
            Part::Close => return Err(TransportRefusal::new(TransportKind::StreamBroken)),
        })
    }

    fn claimed(&self, usage: Usage) -> Usage {
        let Some(t) = usage.reported() else {
            return usage;
        };
        if self.fault == Some(Fault::ClaimsCacheExcluded)
            && t.cached_in_input() == CachedInInput::Unknown
        {
            let claimed = Tokens::none()
                .with_input(t.input().unwrap_or(0))
                .with_output(t.output().unwrap_or(0))
                .with_cache(
                    t.cache_read().unwrap_or(0),
                    t.cache_write().unwrap_or(0),
                    CachedInInput::Excluded,
                );
            return Usage::Reported(claimed);
        }
        usage
    }
}

impl Drop for FakeStream {
    fn drop(&mut self) {
        if self.done || !self.started {
            return;
        }
        let keeps = self.fault == Some(Fault::KeepsSending);
        self.note(|o| {
            o.cancelled = !keeps;
            o.continued = keeps;
        });
    }
}

#[async_trait]
impl TurnStream for FakeStream {
    async fn next(&mut self) -> Option<Result<TurnEvent, TransportRefusal>> {
        if self.done {
            return None;
        }
        if !self.started {
            self.start();
        }
        let part = self.parts.pop_front()?;
        let more_stops = self.fault == Some(Fault::TwoStops) && !self.parts.is_empty();
        let ends = (matches!(part, Part::Stop(_)) && !more_stops)
            || matches!(part, Part::Fail(_) | Part::Close);
        if ends {
            self.done = true;
        }
        if self.fault != Some(Fault::DeliversAhead) {
            self.note(|o| o.delivered += 1);
        }
        match part {
            Part::Close if self.fault == Some(Fault::SilentClose) => None,
            Part::Fail(ref refusal)
                if self.fault == Some(Fault::RetriesSpendCap)
                    && refusal.kind() == TransportKind::SpendCapReached =>
            {
                self.note(|o| o.attempts += 1);
                Some(Err(refusal.clone()))
            }
            other => Some(self.body(other).map(|b| self.event(b))),
        }
    }
}
