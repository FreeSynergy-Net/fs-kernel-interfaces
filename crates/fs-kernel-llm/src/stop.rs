//! Why a turn stopped, and why a stream failed.
//!
//! Pattern: Value Objects. Every enum is `#[non_exhaustive]` and has ONE fail-closed reader: a stop this version does not know
//! never lets a tool call run.

use std::time::Duration;

use crate::names::RequestId;
use crate::provider_text::ProviderText;

/// Which cap of the HOST stopped the turn (never a provider's own limit).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetKind {
    /// More output tokens than allowed.
    OutputTokens,
    /// More tool calls than allowed.
    ToolCalls,
    /// More wall time than allowed.
    WallTime,
    /// The money cap, or the reservation did not fit.
    Money,
}

/// What a provider said about a refusal; all of it is untrusted display text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefusalNote {
    /// The category the provider named.
    pub category: Option<ProviderText>,
    /// The explanation the provider gave.
    pub explanation: Option<ProviderText>,
}

/// Why a turn ended.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StopReason {
    /// The model finished its answer.
    End,
    /// The model asked for tools: the only stop after which the tool calls of the turn may be decided.
    ToolUse,
    /// The model hit its own output limit.
    OutputLimit,
    /// The context is full.
    ContextFull,
    /// The provider refused to answer.
    Refusal(RefusalNote),
    /// A content filter of the provider cut the answer.
    ContentFilter,
    /// The provider paused the turn.
    Paused,
    /// The HOST's own cap stopped the turn (not a provider limit).
    Budget(BudgetKind),
    /// A stop this version has no word for.
    Other,
}

impl StopReason {
    /// Whether the tool calls of this turn may now be decided. The ONE fail-closed reader: only `ToolUse` says yes; a refusal
    /// after a complete tool block, a filter, a pause and any stop not known here say no.
    #[must_use]
    pub fn tool_calls_may_run(&self) -> bool {
        matches!(self, Self::ToolUse)
    }
}

/// What kind of failure a provider or the connection reported.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportKind {
    /// The provider refused the key (a vault reference resolved inside the adapter).
    KeyRefused,
    /// Too many requests: try later.
    RateLimited,
    /// The spend cap of the account is reached: NEVER retried.
    SpendCapReached,
    /// The provider is overloaded.
    Overloaded,
    /// The request itself was wrong.
    BadRequest,
    /// The stream broke or closed without a stop, also after an HTTP 200.
    StreamBroken,
    /// The provider could not be reached.
    Unavailable,
    /// The host's budget did not allow the request.
    BudgetRefused,
    /// A failure this version has no word for.
    Other,
}

/// Retry advice: typed data, the host decides, and a retry counts against the same budget and reserves again.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetryAdvice {
    /// Do not retry.
    Never,
    /// Retry after at least this long.
    After(Duration),
    /// Retry is possible, no time given.
    Later,
}

impl RetryAdvice {
    /// Whether a retry is allowed at all. Fail closed: only `After` and `Later` say yes.
    #[must_use]
    pub fn may_retry(&self) -> bool {
        matches!(self, Self::After(_) | Self::Later)
    }
}

impl TransportKind {
    /// Whether this kind is never retried whatever the provider advises.
    #[must_use]
    pub fn never_retried(self) -> bool {
        !matches!(
            self,
            Self::RateLimited | Self::Overloaded | Self::StreamBroken | Self::Unavailable
        )
    }
}

/// Pattern: Value Object - a typed failure of a provider or stream: kind, retry advice, the request id. Replaces a stop: a stream
/// ends with exactly one stop OR exactly one of these. No secret, no free sentence (the message is a `ProviderText`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportRefusal {
    kind: TransportKind,
    retry: RetryAdvice,
    request: Option<RequestId>,
    message: Option<ProviderText>,
}

impl TransportRefusal {
    /// A failure of `kind`; the advice is `Never` until [`Self::with_retry`] says otherwise (and never for a kind that is never retried).
    #[must_use]
    pub fn new(kind: TransportKind) -> Self {
        Self {
            kind,
            retry: RetryAdvice::Never,
            request: None,
            message: None,
        }
    }

    /// The same failure with the provider's retry advice (ignored for a kind that is never retried, such as the spend cap).
    #[must_use]
    pub fn with_retry(mut self, retry: RetryAdvice) -> Self {
        self.retry = retry;
        self
    }

    /// The same failure with the id the provider gave to the request.
    #[must_use]
    pub fn with_request(mut self, request: RequestId) -> Self {
        self.request = Some(request);
        self
    }

    /// The same failure with the provider's message (sanitized, display only).
    #[must_use]
    pub fn with_message(mut self, message: ProviderText) -> Self {
        self.message = Some(message);
        self
    }

    /// What kind of failure.
    #[must_use]
    pub fn kind(&self) -> TransportKind {
        self.kind
    }

    /// The retry advice: `Never` for a kind that is never retried, whatever was set.
    #[must_use]
    pub fn retry(&self) -> RetryAdvice {
        if self.kind.never_retried() {
            RetryAdvice::Never
        } else {
            self.retry
        }
    }

    /// The provider's request id.
    #[must_use]
    pub fn request(&self) -> Option<&RequestId> {
        self.request.as_ref()
    }

    /// The provider's message, for display.
    #[must_use]
    pub fn message(&self) -> Option<&ProviderText> {
        self.message.as_ref()
    }
}

impl std::fmt::Display for TransportRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "transport refused: {:?}", self.kind)
    }
}

impl std::error::Error for TransportRefusal {}
