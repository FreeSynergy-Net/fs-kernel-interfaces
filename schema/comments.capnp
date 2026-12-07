# fs-comments contract — DRAFT 0.1 (2026-11-11; owner, method names and the trash rule: 2026-12-07)
#
# Pattern: Repository - one provider holds the notes ABOUT other objects behind this contract; the author is a value taken
# from the caller's seat, never an argument.
# STATUS: DRAFT, PROVISIONAL (ADR 0045: a draft until two independent users have tested it, then 1.0).
# Owner of the topic: the module `fs-module-comment` (not built yet). Consumers so far: none (0 of 2). Another module may
# show comments by reading this provider and never keeps its own copy. Not part of this topic: delivery, recipients,
# encryption, conversations, the timeline, places inside a text, the content of the commented object.
#
# A comment is an AS2 `Note` (ADR 0020) about another object. It is its own object, never a member of the object it is about:
#   - `envelope.context`      = the IRI of the commented object (a task, a wiki block ...);
#   - `envelope.inReplyTo`    = the IRI of the comment it answers; empty = a comment on the object itself;
#   - `envelope.attributedTo` = the author as an **actor IRI**. A reference to a person of fs-people is only resolved for
#     display and never stored. The provider sets the writer's own actor from the seat; the caller cannot name one.
# Threads are one level deep: `inReplyTo` must name a comment that itself has no `inReplyTo`, on the same `context`; otherwise the
# call fails with the problem `invalid-reply` (RFC 9457, status 422). The Web Annotation model (a selector for a place in a text)
# may be added later; nothing here builds it.
#
# Bots (version 1): `create`, `update`, `delete`, `restore` and `purge` from a seat whose actor is a bot are refused with the problem
# `not-a-person`. A seat does not yet say who the bot itself is, and the person a bot acts for is never the author.
# Reading by a bot follows the normal rules.
#
# Deleting (the kind `comment` is in the set `records.trash`):
#   - `delete` puts the comment into the trash: readers see a placeholder in its place (no body, no author text), so that a
#     thread does not break;
#   - `restore` brings it back as it was;
#   - `purge` (or the setting "delete is final") makes the AS2 `Tombstone` final: the body is gone for good; the placeholder
#     stays as long as a reply hangs on it;
#   - `tombstone = true` means "the placeholder is shown", in both states; `body` is empty then;
#   - in the placeholder `envelope.attributedTo` is EMPTY for every reader, in the trash and after purge; the id, `context`,
#     `inReplyTo` and the time stay. The author sees the own trashed comment in the trash view of the set;
#   - `restore` and `purge`: the author. The owner of the commented object may delete, but not restore another person's text
#     into view. Both are command keys of the module; this interface has no method for them.
#
# Commands: the module declares the kind `comment` in its `catalog/commands.json` in the set `records.trash` version 1, which
# includes `records` version 1 and through it `records.read` (`data/function-sets.txt` names sets and words, never kinds):
# comment.create, comment.update, comment.delete, comment.restore, comment.purge, comment.get, comment.list;
# `comment.search` is declared `absent` until the generic reader serves it. `comment.subscribe` is the module's own key.
#
# Provider rule (ADR 0045): every provider offers all methods; what truly cannot be done answers `unsupportedProblemType`.
# Capability ids of the methods: comment.list, comment.create, comment.update, comment.delete, comment.subscribe.
# A comment of a sensitive object (ADR 0029) inherits the mark; the provider refuses list and export like for the object.
#
# Evolution rules (Cap'n Proto): never renumber or remove fields/methods; only append.

@0xeef17f58a86f6efa;

using C = import "common.capnp";
using Uuid = C.Uuid;
using Timestamp = C.Timestamp;
using Cursor = C.Cursor;
using Envelope = C.Envelope;
using CapabilityList = C.CapabilityList;
using SupportReport = C.SupportReport;
using ChangeListener = C.ChangeListener;
using Subscription = C.Subscription;

struct Comment {
  envelope  @0 :Envelope;         # AS2 `Note` (`Tombstone` once deleted); see above for the members used
  body      @1 :Text;             # plain text; empty while the placeholder is shown
  tombstone @2 :Bool;             # the placeholder is shown: in the trash, or purged (see above)
  deleted   @3 :Timestamp;        # when it was deleted; only meaningful if `tombstone`
  revision  @4 :UInt64;           # changes at every write (for `update`); compare for equality only
}

# one page of the comments of one context, oldest first; a reply follows the comment it answers
struct CommentPage { items @0 :List(Comment); next @1 :Cursor; }

interface Comments {
  capabilities  @0 () -> (capabilities :CapabilityList);
  supportReport @1 () -> (report :SupportReport);
  list          @2 (context :Text, cursor :Cursor) -> (page :CommentPage);                       # comment.list
  # `inReplyTo` empty = a comment on the context itself
  create        @3 (context :Text, body :Text, inReplyTo :Text) -> (comment :Comment);           # comment.create
  # Only the author; only if the comment still has `revision`, else it fails with a reason starting `conflict:`.
  update        @4 (id :Uuid, revision :UInt64, body :Text) -> (comment :Comment);               # comment.update
  # The author, or the owner of the commented object; into the trash (see above), answers the placeholder.
  delete        @5 (id :Uuid) -> (comment :Comment);                                             # comment.delete
  subscribe     @6 (context :Text, listener :ChangeListener) -> (subscription :Subscription);   # comment.subscribe
}
