# fs-kernel-notification

The notification standard of FreeSynergy: what a program says to the person (a message, a failure, a question) and the port that shows it.

Parts written with AI assistance (Claude). Working version, only lightly tested, may change.

## What it is

- Value objects: `Message` (the NAME of a text and typed parameters, never a sentence), `Notification` (title, body, urgency, category, expiry, actions, replaces, scope), `Action`, `Urgency`, `Expire`, `CloseReason`, the ids `NoteId`, `ActionId`, `Category`, `Scope`, and `Remember` / `Offer` (the box "remember this answer", as data a frontend draws).
- The port `Outlet`: where a notification is shown (`Form`: toast, modal, system). A frontend and a system adapter each implement it.
- The event shape (`Event`, `Observer`, `Open`, `Outcome`) and the keys of the three commands (`NotificationCommand`: `notification.tell`, `notification.ask`, `notification.close`).
- The names of the texts of the notices (`NoticeText`); the sentences live in the texts of the components.

## Feature

- `conformance`: the rows every `Outlet` must pass (`conformance::run_outlet_conformance`) and a fake outlet that passes them.

## What is deliberately not here

The facade that issues ids and checks answers, the rule that chooses the form (a setting), and the remembering over settings: behaviour over a store, not part of the standard's objects.

## Licence

MIT OR Apache-2.0.
