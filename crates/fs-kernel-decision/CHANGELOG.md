# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

- Added (additive, AI-written, Claude Sonnet 5.5, c6; operator family, paper `PAPER-operators-a3-2026-12-24`): the parent trait `Operator` (pure; stable `OperatorKind` and `OperatorVersion`), its children `Filter` (three values = `Answer`, no second enum), `Transformer`, `Router` (exactly one output: none and two matches are a refusal, `ROUTER_NONE`, `ROUTER_AMBIGUOUS`), `Distributor` (decides only the recipient list, sends nothing) and `Aggregator` (trait only, no implementation), and the refusal `OperatorNo` (who said no, and a code). Kit (feature `conformance`): `OperatorSuite` with `OperatorFixture`, rows O1 to O5 (`OPERATOR_PURE`, `OPERATOR_THREE_VALUES`, `OPERATOR_REFUSAL_NAMES`, `OPERATOR_ROUTER_AMBIGUOUS`, `OPERATOR_DISTRIBUTOR_LIST`) and five new `KitCode` variants. Release: the next minor, by the release commit.

## 0.8.9

- Changed (AI-written, Claude Sonnet 5.5): the minimum of `fs-kernel-types` is 0.2.6 (raised for the whole workspace). No API change.

## 0.8.8

- Added (additive, AI-written, Claude Sonnet 5.5, c10; card E1 of the spread enums): `Ruling::is_yes`, `is_no`, `is_nothing`, `is_not_yet` and `Ruling::into_result(no, nothing, not_yet)`: a caller that branches on a ruling asks by name or turns it into a `Result` with one closure per stop, instead of matching the four answers itself.

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types and fs-kernel-types-conformance instead of the retired fs-conformance (no API change).
