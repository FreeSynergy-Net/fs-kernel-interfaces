# fs-kernel-llm

The language-model contract of FreeSynergy: how anything in FreeSynergy talks to a language model, and what comes back.

Parts written with AI assistance (Claude). Working version, only lightly tested, may change.

## What it is

- The port `ModelTransport` (`turn` streams `TurnEvent`s through a `TurnStream`; dropping the stream cancels the provider request) and the catalog port `ModelCatalogSource`. No provider is part of the contract; model ids, context sizes, prices and abilities are catalog data.
- Actor and run on every ask and every event (`AiActor`, `RunMark` of fs-kernel-interfaces).
- Tool calls are typed REQUESTS (`ToolCall`: call id, `CommandKey`, the typed arguments of an `Invocation`). The trait `ToolGate` turns them into a `ToolResult` (`Done`, `Refused`, `Proposed`); the order of the gate is documented and run by the kit's reference gate. The real gate is the host's.
- The not-for-remote rule (`RemoteSafety`, fail closed), the secret rule (no type holds key bytes), and the turn budget (`TurnBudget`, `BudgetMeter`, `Metered`: the minimum of three optional caps, a money cap in an exact `Measure`).

## Feature

- `conformance`: the rows every `ModelTransport` must pass (`conformance::run_transport_conformance`), a fake transport, the reference gate and the faults (mutants) the rows must catch.

## What is deliberately not here

Sessions, handoff, the chat window, any provider adapter, the real gate (the host decides), key storage (the vault).

## Licence

MIT OR Apache-2.0.
