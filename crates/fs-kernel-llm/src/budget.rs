//! The budget of one turn: the minimum of three optional caps.
//!
//! Pattern: Value Object + Specification (meet: a cap only narrows). The caps come from DATA (account data of `fs-group-ai`,
//! settings, the permit profile of the run), never from a constant. A cap that is absent does not raise the others; a dimension that
//! NO cap names is zero (fail closed: nothing allowed); the same for money when the model has a price (no source names a cap: the turn stops before sending). Wall time is checked only at poll boundaries, so the host's timeout is the hard bound. The money cap is a `Measure` (exact decimal, ISO 4217 unit): no floats, no
//! micro-units, checked comparison, a different currency is REFUSED and never converted.

use std::time::Duration;

use fs_kernel_types::Measure;
use fs_kernel_types::coded::Coded;

use crate::codes::{LlmCode, keys};

/// Pattern: Value Object - the caps one source (account, settings, profile) names; each may be absent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BudgetCaps {
    output_tokens: Option<u64>,
    tool_calls: Option<u64>,
    wall: Option<Duration>,
    money: Option<Measure>,
}

impl BudgetCaps {
    /// No cap at all.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The same caps with a cap of output tokens.
    #[must_use]
    pub fn with_output_tokens(mut self, max: u64) -> Self {
        self.output_tokens = Some(max);
        self
    }

    /// The same caps with a cap of tool calls.
    #[must_use]
    pub fn with_tool_calls(mut self, max: u64) -> Self {
        self.tool_calls = Some(max);
        self
    }

    /// The same caps with a cap of wall time.
    #[must_use]
    pub fn with_wall(mut self, max: Duration) -> Self {
        self.wall = Some(max);
        self
    }

    /// The same caps with a money cap (checked in [`TurnBudget::effective`]).
    #[must_use]
    pub fn with_money(mut self, max: Measure) -> Self {
        self.money = Some(max);
        self
    }
}

/// The smaller of two optional caps; an absent cap does not raise.
fn least<T: Ord + Copy>(caps: [Option<T>; 3]) -> Option<T> {
    caps.into_iter().flatten().min()
}

/// Pattern: Value Object - the effective limits of one turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnBudget {
    max_output_tokens: u64,
    max_tool_calls: u64,
    max_wall: Duration,
    money: Option<Measure>,
}

impl TurnBudget {
    /// The effective budget: for each dimension the MINIMUM of the caps of `account`, `settings` and `profile`.
    ///
    /// # Errors
    /// `money-invalid`: a money cap is no money, or two money caps count in different currencies (never converted).
    pub fn effective(
        account: &BudgetCaps,
        settings: &BudgetCaps,
        profile: &BudgetCaps,
    ) -> Result<Self, Coded<LlmCode>> {
        let bad = || Coded::new(LlmCode::MoneyInvalid).with_text(keys::WHAT, "cap");
        let mut money: Option<Measure> = None;
        for cap in [&account.money, &settings.money, &profile.money]
            .into_iter()
            .flatten()
        {
            if !cap.is_money() {
                return Err(bad());
            }
            money = Some(match money {
                None => cap.clone(),
                Some(have) => match have.compare(cap).map_err(|_| bad())? {
                    std::cmp::Ordering::Greater => cap.clone(),
                    _ => have,
                },
            });
        }
        Ok(Self {
            max_output_tokens: least([
                account.output_tokens,
                settings.output_tokens,
                profile.output_tokens,
            ])
            .unwrap_or(0),
            max_tool_calls: least([account.tool_calls, settings.tool_calls, profile.tool_calls])
                .unwrap_or(0),
            max_wall: least([account.wall, settings.wall, profile.wall]).unwrap_or(Duration::ZERO),
            money,
        })
    }

    /// The most output tokens.
    #[must_use]
    pub fn max_output_tokens(&self) -> u64 {
        self.max_output_tokens
    }

    /// The most tool calls.
    #[must_use]
    pub fn max_tool_calls(&self) -> u64 {
        self.max_tool_calls
    }

    /// The most wall time.
    #[must_use]
    pub fn max_wall(&self) -> Duration {
        self.max_wall
    }

    /// The money cap of the turn; `None` = no money cap named by any source. For a PRICED model that means the turn does not run
    /// (`Metered::open` stops it with `Budget(Money)` before anything is sent); an unpriced LOCAL model needs none (cost zero), an unpriced REMOTE model never runs.
    #[must_use]
    pub fn money(&self) -> Option<&Measure> {
        self.money.as_ref()
    }
}
