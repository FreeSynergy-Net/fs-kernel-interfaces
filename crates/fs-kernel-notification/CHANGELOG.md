# Changelog

Baseline: new crate, no lockstep history (it never was part of a lockstep release); its own version and this file are the whole record.

## 0.1.0

- Added (AI-written, Claude Sonnet 5.5, c6): new crate `fs-kernel-notification` (moved from fs-kernel-components `fs-notification`, split per Advisor1): the value objects `Message`, `TextName`, `ParamName`, `NoteId`, `ActionId`, `Category`, `Scope`, `Action`, `Notification`, `Urgency`, `Expire`, `CloseReason`, `Remember`, `RememberKey`, `RememberTarget`, `Offer`, `Outcome`, `Open`; the port `Outlet` with `Form`, `Window`, `Situation`; the event shape `Event` and `Observer`; the commands as `NotificationCommand` (keys `notification.tell`, `notification.ask`, `notification.close` as `CommandKey`); the names of the texts as `NoticeText` (`TextName`, no sentences); the codes `NotificationCode`. No dependency on fs-components, fs-settings or the MF2 library. Conformance kit (feature `conformance`): `run_outlet_conformance` and the fake `FakeOutlet`. The facade `Notifications`, the `Policy` and the remembering over settings are NOT here (behaviour over a store; they move next to the settings lib). Working version, only lightly tested, may change.
