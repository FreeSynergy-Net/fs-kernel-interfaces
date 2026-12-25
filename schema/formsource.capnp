# DRAFT contract `FormSource` (owner fs-forms; PLAN-quelle-und-abgleich section 2, order SQ-1b). Every module service serves it next to its
# own contract, the way it serves `Control`: the host (fs-starter) finds the service, checks it and connects; fs-forms draws by the
# form (`schema/forms.txt`). The form names are NOT part of this file (they are data in `forms.txt`, read by `fs_interfaces::forms`).
# Handshake: `hello` answers a plain level number (`FORM_SOURCE_LEVEL` in `fs_interfaces::forms`), never a name like `_v2`. A change that
# breaks is not a new level (it raises the minimum or is a new contract); levels are cumulative and a higher one only appends methods and fields. Evolution (Cap'n Proto): only append, never renumber or remove.
# Answers are foreign data for the caller: it keeps its own limits (page size, bytes, time) and masks control characters before drawing.
# A service that serves example data says `provider = "fake"`; the window then shows "example data" and never passes it off as real.

@0xfa9420fd361f284b;

using Common = import "common.capnp";

enum HiddenReason {
  noRight   @0;                                  # the asking person has no right to the field
  sensitive @1;                                  # the field is sensitive
}

struct HiddenField { path @0 :Text; reason @1 :HiddenReason; }
# Pattern: Value Object - one language of a name the system gave (ActivityStreams 2 `nameMap`).
struct LangText    { lang @0 :Text; text   @1 :Text; }   # lang = BCP 47 as written; the reader parses it into a language
struct Value       { path @0 :Text; text   @1 :Text;     # dotted field name of the module, value as text
  textMap @2 :List(LangText); }  # appended (TX-CAL): all languages of a name the system gave, never one picked for the caller; empty = `text` is as written (a person's own words, untagged). With a `textMap`, `text` stays filled with the untagged or English value, so an old reader shows what it showed before
  # textMap is filled only by the service in answers (page records, Node.values, scene values); in invoke/invokeIf/invokeBy args it must be empty - a non-empty textMap is refused `bad-arguments`, never ignored.

# One record as the service shows it to the asking person.
struct RecordView {
  id     @0 :Text;
  may    @1 :List(Text);                         # commands (own `commands.json` of the module) this person may run on it
  hidden @2 :List(HiddenField);
  values @3 :List(Value);  # one `Value` per field; a channel marked `repeats` in forms.txt may repeat its `path`, once per item (rule in `FormSource`)
  revision @4 :Text;  # appended (0.6.12): the revision token of the record, opaque to the host; empty = none. A caller sends it back as `invokeIf.expect`; a module fills it where a command of the type declares `expect: required`
  kind     @5 :Text;  # appended: the kind of the record (a `KindName`, e.g. `Task`); empty = not named (an old service); the host fills it from the kind of the STORE record
}

# What a write made or changed (appended with `invoke` in SW-1): the record it points at and a short text for people (a code, never a foreign sentence).
# Both empty = the command made or changed no record (for example a delete).
struct WriteResult { record @0 :Text; text @1 :Text; change @2 :ChangeRef; }   # @2 appended (level 2); an old service leaves it empty

# Pattern: Value Object - why a page is empty although nothing failed: a problem kind word and the NAME of a shared text
# (`common.not-set-up-yet`); a frontend keys on `kind` and shows the text it knows by that name. Appended (0.6.17).
struct Notice { kind @0 :Text; text @1 :Text; }

struct RecordPage {
  records        @0 :List(RecordView);
  total          @1 :UInt64;                     # exact total; read `hasTotal`
  hasTotal       @2 :Bool;
  totalEstimated @3 :UInt64;                     # estimated total; read `hasEstimate`
  hasEstimate    @4 :Bool;
  may            @5 :List(Text);                 # commands the asking person may run on the SET (not on one record), e.g. `task.create`: whether a "new card" control is open
  notice         @6 :Notice;                     # appended (0.6.17): unset = an ordinary page; set = the page is empty on purpose (kind, e.g. `not-set-up-yet`)
}

# Stufe 3 (level 2), appended: who changed what, the compare-and-set conflict, undo and the push of changes.
# Pattern: Value Object - where a change came from (given by `introduce`, never a right) and who made it (from the connection).
struct Origin {
  person   @0 :Text;   # IRI of the person (PersonRef.id), from the connection of the module; never from the caller
  program  @1 :Text;   # AppStream id, given (introduce); empty allowed
  instance @2 :Text;   # instance of the program (host process/window), given; empty allowed
  device   @3 :Text;   # device key (later the iroh NodeId), never a display name; empty allowed
}

# Pattern: Idempotent Receiver - the same non-empty key acts once; the repeat gets the same answer.
# Deviation: an opaque text of the run; the module only compares for equality.
struct StepRef { run @0 :Text; step @1 :Text; }          # both empty = no run

# Pattern: Memento (reference) - the module holds the data, the caller only the reference.
struct ChangeRef {
  activity @0 :Common.Uuid;   # head activity of the unit (UUIDv7) = id of the change
  object   @1 :Text;          # record id (Envelope.id, UUIDv7 as text)
  revision @2 :Text;          # objects.rev after the change (decimal text)
  before   @3 :Text;          # objects.rev before; empty at create
  origin   @4 :Origin;
  kind     @5 :Text;          # AS2: Create | Update | Delete | Undo
  at       @6 :Common.Timestamp;
  undoes   @7 :Common.Uuid;   # at kind = Undo: the change taken back; else 0
}

# Pattern: Value Object - one field of the conflict: what the record has now and what the caller wanted.
struct FieldClash { path @0 :Text; current @1 :Text; mine @2 :Text; }

# Pattern: Value Object - the conflict, typed, in the answer.
# Deviation: not a problem extension. `Common.Extension` carries only text pairs; a list of triples would be an invented encoding.
# The problem still has type `form-source-conflict`, 409 and `issue=changed-since`; the details are here.
struct Conflict { by @0 :ChangeRef; fields @1 :List(FieldClash); }

# Pattern: Observer - receiver of the changes of a form; rules as `Common.ChangeListener` (stream, `ended`, never answer with an error).
# Deviation: an own receiver with `ChangeRef` instead of `Common.Change`/Envelope: the records of FormSource are field views, not
# envelopes, and `changes` (query) and `watch` (push) deliver the same element this way.
interface ChangeSink {
  changed @0 (change :ChangeRef) -> stream;
  ended   @1 (problem :Common.Problem) -> ();
}

# Level 3 (object model, OM-2), appended: the whole command (kind, activity, trail) and the tree. The Rust side is `fs_interfaces::object`.

# Pattern: Call Stack as a value - one running workflow above a command (`object::Frame`).
struct Frame {
  workflow @0 :Text;   # key of the workflow
  input    @1 :Text;   # fingerprint of its input (hex of the hash over the canonical bytes)
}

# Pattern: Value Object - a set of field names (dotted, of the module), or everything (`object::Disclosure`). Empty = nothing (fail closed).
struct Disclosure {
  everything @0 :Bool;
  fields     @1 :List(Text);                     # read only when `everything` is false
}

# Pattern: Parameter Object - which tree is asked (`object::TreeAsk`).
struct TreeAsk {
  kind  @0 :Text;          # kind of the root
  root  @1 :Text;          # id of the root
  form  @2 :Text;          # `name@x.y.z`; its channels name the fields that are asked
  depth @3 :UInt32;        # levels below the root; 0 = the root alone
  asked @4 :Disclosure;    # the module meets it with the owner's maximum; the asker never gets more
  after @5 :Text;          # cursor of `Node.more`, to go on below ONE node; empty = from the start (rules at `tree`)
}

# Pattern: Composite - one object of the view (`object::Node`). A record the asker may not see is ABSENT: no node, not counted,
# and `more` never tells that it exists. An object already shown above comes as a reference (`id` set, no children), so a cycle ends.
struct Node {
  id       @0 :Text;                             # empty for a node that is no object
  kind     @1 :Text;
  role     @2 :Text;                             # how it hangs on its parent; empty at the root
  values   @3 :List(Value);
  hidden   @4 :List(HiddenField);                # asked fields of a SHOWN record that are not given, and why
  children @5 :List(Node);                       # in the order of the module
  more     @6 :Text;                             # cursor if there are more children than given; empty = complete (a node without an id never carries it)
}

interface FormSource {
  # Pattern: Remote Proxy - the host talks to the module service through this capability as to an object; the module stays its own process.
  # Deviation: not transparent - every answer is foreign data (own limits, mask control characters), errors are visible, no silent retry.
  #
  # Form key: ONE spelling, `name@x.y.z` (SemVer 2.0.0), everywhere (forms.txt, this wire, forms.json, layouts, messages). A reader also accepts the
  # short form `x.y` as `x.y.0` (tolerant reader; `fs_interfaces::forms::parse_key`); a writer sends `x.y.z` (`forms::key`). A service compares
  # name + major + minor; the patch does not count (it is never raised for forms).
  #
  # Errors (Level 1, fixed):
  #   `hello`/`page`/`blob`: a failure is an RPC exception whose text carries the `Common.Problem` (fs-rpc `problem/wire.rs`): a read has no partial answer.
  #   `invoke`: every domain refusal is in the ANSWER (`failed = true` + `problem`; `failed = false` means `problem` is empty). An RPC exception
  #   at `invoke` means only "line or service broken" (reconnect), so a caller can tell a refusal (tell the person) from an outage.
  #   Problem type = short relative URI reference `form-source-<kind>`:
  #     method  kind              status
  #     page    unknown-form      404
  #     page    unknown-scope     404
  #     page    bad-arguments     400   (cursor)
  #     blob    unsupported       501
  #     blob    unknown-record    404
  #     invoke  unknown-command   404
  #     invoke  forbidden         403
  #     invoke  bad-arguments     400
  #     invoke  unknown-record    404
  #     invoke  rejected          422
  #     invoke  conflict          409
  #     invoke  internal          500
  #
  #   Three rules that were gaps (stated here, no wire change):
  #   - `limit = 0` means "the service's own default page size" (never an empty page for a non-empty set without a `where`); a larger `limit` may be capped by the
  #     service to its own maximum, and `next` then says whether more follows.
  #   - Without a `where`, an empty page has an empty `next`. Under a `where` ONLY an empty `next` means the end: a page may be
  #     short or empty and still carry a cursor (the service stopped at its maximum of examined records).
  #   - What is counted as examined are records THIS asker may see. A record the asker may not see never shapes a page:
  #     not its length, not its cursor, not the number of pages.
  #   - A service's maximum of examined records is not below its maximum page size.
  #   - A service that waits for its owner answers every page empty with `notice.kind = not-set-up-yet` and refuses every other call `form-source-not-set-up-yet` 503.
  #   - A refused write (`failed = true`) leaves `result` empty: it names no record and carries no text.
  #
  #   Values: a value of art `time` (in `page` records, also a `facts` field of art time, and in `invoke` args; for example `due`) is an RFC 3339
  #   `date-time` (section 5.6) WITH an offset or `Z`, never a local time without offset. Channel `progress` is a percentage 0..100.
  #   Repeated values (cards-in-columns@1.4.0 `assignee`, single-record@1.2.0 `fields`; text only): a channel that the catalog comment marks `repeats` has one `Value` per item, all with the same `path`, in the order of the module; every other channel has at most one, as the version of that form says; a reader of an older Minor takes repeated `path`s as several items in order (tolerant reader).

  hello @0 () -> (level :UInt32, provider :Text);
  # The level of this contract the service speaks (a plain number, 1 today) and who it is (`fake` for example data).
  # A caller refuses a level it does not know, visibly.

  page @1 (form :Text, scope :Text, cursor :Common.Cursor, limit :UInt32, where :Common.ConditionSpec, type :Text)
       -> (page :RecordPage, next :Common.Cursor, type :Text);
  # Records for a form (`name@x.y.z` of `forms.txt`), values by the field names of the module. `scope` narrows them (a board, a group, a
  # time range; its meaning belongs to the module, empty = all the person may see). `next` empty = the end. Unknown form or scope:
  # the call fails with a `Common.Problem` (`form-source-unknown-form`, `form-source-unknown-scope`).
  #
  # `type` (appended; empty = not named): the type of the source that asks, the `type` of its entry in the module's
  # `catalog/forms.json`. A service keys its forms by type AND `name@major.minor`:
  #   - Empty: the form key alone decides, as before; of several types under one key the one declared FIRST answers.
  #   - Named: only that type's entry answers; a type this service does not serve for the form is `form-source-unknown-form`.
  #   - A service that does not know the field ignores it and answers by the form key, as before. So a caller names a type
  #     only for a (type, form) the module declares, and no module declares one form for two types unless it reads `type`.
  #   - Answer `type` (appended): a service that reads the field echoes the type of the entry that answered; empty = not
  #     read. A caller that NAMED a type refuses an answer, every page of it, whose `type` is empty or another one
  #     (`fs_interfaces::module::PageQuery::admit`): an older service ignores the field and answers by the form key.
  #
  # `where` (level 3; unset = every record): a condition as data, the same shape as every other condition of the object model.
  # The service asks it once per record, with the facts `about.record` (the id) and `about.kind` (the kind) added by the
  # service itself - a caller that sends an argument starting with `about.` is refused (`bad-arguments`).
  #   - Only a record the condition answers YES for is on the page. NO and OPEN leave it out.
  #   - A record that is left out is not counted: `total` and `estimate` are of the shown records, the cursor runs over them.
  #   - Under a `where`, `total` and `estimate` are counted over the CUT records that answered YES, or are answered "not known";
  #     they are never the store's count of a filter that was handed down. The cursor carries no count of what was skipped.
  #   - The condition is asked AFTER rights and disclosure, about what THIS asker is given: a leaf that reads a field the asker
  #     is not given for this record answers OPEN, whatever the value is. `not` of OPEN is OPEN. So `where` never tells
  #     anything about a field that `page` would not show.
  #   - A service examines at most its own maximum of records per call. When that is reached it answers a SHORT page WITH a
  #     cursor: never "no more" before the end, never a failure. The host goes on with the cursor.
  #   - What can be filtered is declared per form: the list `filters` (filter leaf kinds) of the form's entry in the module's
  #     `catalog/forms.json`; no list or an empty one = the form cannot be filtered. The server side refuses a `where` for such
  #     a form (`unsupported`), and a leaf kind outside the list (`bad-arguments`), before the module is asked.
  #   - Only leaf kinds the service DECLARED as filter leaves for this form may stand in a `where`. A filter leaf reads nothing
  #     but the cut record and the `about.*` facts. Every other kind - also one the service knows for rights or workflows
  #     (member of a group, may do X) - fails the whole call (`bad-arguments`).
  #   - An unknown or doubled argument, or a tree deeper or larger than the service allows: the whole call fails
  #     (`bad-arguments`); a part is never ignored.
  #   - A service that cannot filter this form fails with `unsupported`; it never answers the unfiltered page.
  #   - A service below level 3 does not read the parameter: the host sends `where` only after `hello` said level 3.
  #
  # Problem kinds appended to the table above (level 3):
  #   method    kind              status
  #   page      bad-arguments     400   (the condition)
  #   page      unsupported       501   (cannot filter)

  blob @2 (record :Text, field :Text) -> (blob :Common.Blob);
  # The bytes of an image or file field of one record (screenshots of capture).

  invoke @3 (command :Text, record :Text, args :List(Value)) -> (failed :Bool, problem :Common.Problem, result :WriteResult);
  # Writing, for example "move a card".
  # Pattern: Command - a write command is a value (contract key, record, arguments by field name) that the module checks and runs.
  # Deviation: level 1 without id, expectation and undo; those come appended with level 2 (invokeIf/revert/StepRef).
  # Position (S1 E3): a place in an ordered set is NEVER an integer index. A move names its neighbours by record id (`after` = the record it
  # comes right after, `before` = the record it comes right before); a fractional key is made only by the module, never by the caller.
  # `args` carry the FIELD NAMES of the module (its `forms.json` map), never channel names (`lane`/`order`): the bridge channel -> field is the
  # `map` of the module, translated once by the caller (fs-forms-run `args_of`). The service checks them strictly against the `params` of the
  # command: unknown or doubled argument, or a missing required one = `form-source-bad-arguments`. `command` is the contract key (`card.move`),
  # not the host id (`planning.card.move`). Only commands of the module's own `commands.json` are allowed; the service checks the rights.
  # At a create of `cards-in-columns`, the field the module maps from channel `lane` is optional: if it is missing and the module has exactly ONE
  # lane (for example one board), that one is meant; none or several = `form-source-bad-arguments` 400 with a text for people, never a silent guess.
  # `failed = false`: done, `problem` empty.
  # `result` (appended): the record the command made or changed (`record`, empty for a delete) and a short text. A caller that creates a card and
  # moves it at once, or a workflow step that hands on the new record, reads it from here; an old service leaves it empty.

  # ---- Level 2 (Stufe 3), appended: @4 to @8. A service of level 1 answers these with `unimplemented`; the host asks `hello` first. ----

  invokeIf @4 (command :Text, record :Text, args :List(Value), expect :Text, step :StepRef)
           -> (failed :Bool, problem :Common.Problem, result :WriteResult, conflict :Conflict);
  # Pattern: Command - a write command with an expectation (compare-and-set) and a step; the answer names the change.
  # expect = objects.rev of the record as decimal text; empty = any. If it does not match: failed, form-source-conflict 409, `conflict` filled.
  # A form source below level 2 MAY serve `invokeIf` for the commands that declare `expect`; the host tries it once, without a session. If the source refuses
  # or says `unimplemented`, the host answers with the notice `host-notice-invoke-expect-unsupported` and NEVER falls back to a plain invoke.
  # The same non-empty step: no second effect, the same answer (same ChangeRef), also after a restart of the module.

  revert @5 (change :Common.Uuid, step :StepRef)
         -> (failed :Bool, problem :Common.Problem, result :WriteResult, conflict :Conflict);
  # Pattern: Compensating Transaction (Memento) - writes the before-images of the unit as a new `Undo` unit. Repeating = revert of the Undo.
  # Deviation: compare-and-set; it fails visibly: form-source-conflict 409 (+conflict.by), form-source-not-revertible 422, form-source-gone 410.

  changes @6 (scope :Text, cursor :Common.Cursor, run :Text, limit :UInt32) -> (items :List(ChangeRef), next :Common.Cursor);
  # Pattern: Observer (query). run empty = the changes of the own program (origin.program from introduce), newest first;
  # run set = only those of this run (to settle after a crash). scope as at `page`.

  introduce @7 (program :Text, instance :Text, device :Text) -> ();
  # Pattern: Context Object (login) - holds for THIS connection until it ends; "given", counts for history/undo, never for rights.
  # Twice on one connection: the second value holds. Without introduce: origin.program/instance are empty.

  watch @8 (form :Text, scope :Text, sink :ChangeSink) -> (subscription :Common.Subscription);
  # Pattern: Observer - every change in the scope, by WHOMEVER (other programs too), after the commit. Dropping the subscription ends it.
  #
  # Problem kinds appended to the table above (level 2):
  #   method    kind              status
  #   invokeIf  conflict          409
  #   revert    conflict          409
  #   revert    not-revertible    422
  #   revert    gone              410
  #   revert    unknown-change    404
  #   changes   bad-arguments     400
  #   watch     unknown-form      404   (watch throws an RPC exception like `page`)

  # ---- Level 3 (object model), appended: @9 and @10. A service below level 3 answers these with `unimplemented`; the host asks `hello` first. ----

  invokeBy @9 (command :Text, record :Text, args :List(Value), expect :Text, step :StepRef, kind :Text, activity :Text, trail :List(Frame))
           -> (failed :Bool, problem :Common.Problem, result :WriteResult, conflict :Conflict);
  # Pattern: Command - the whole `object::Command`: `invokeIf` plus the kind of object, its AS2 activity and the workflows above it
  # (`trail`, outermost first; empty = sent by a person or program directly). Everything said at `invokeIf` holds, also the answers.
  # There is NO sender here: the receiving end stamps it from the connection. `kind`, `activity` and `trail` are what the caller says
  # (foreign data): no right depends on them; the command is looked up by its key. The trail is passed on unchanged.

  tree @10 (ask :TreeAsk) -> (root :Node);
  # Pattern: Composite (query) - a view of the graph from a chosen root. A read: a failure is an RPC exception like `page`.
  # A node tree is foreign data: the caller keeps its own limits (depth, nodes, bytes).
  # The module keeps its OWN maximum of depth and nodes, whatever is asked.
  #
  # Going on: `Node.more` belongs to ONE node. Going on = a new `tree` ask with `root` = that node's `id`, `kind` = its kind,
  # and the cursor in `TreeAsk.after`; empty = from the start. The answer's root is that node again, its children are the next ones.
  #   - A node WITHOUT an id (a renderer's grouping) never carries `more`: its children come complete or the cut is made at the
  #     object above.
  #   - A cursor is opaque, bound to the asker and the ask (another asker, another root or another `asked` -> `bad-arguments`),
  #     and never tells how many are left.
  #
  # Problem kinds appended to the table above (level 3); `invokeBy` has those of `invokeIf`:
  #   method    kind              status
  #   tree      unknown-form      404
  #   tree      unknown-record    404   (also a root the asker may not see)
  #   tree      unsupported       501
  #   tree      bad-arguments     400   (cursor)

  narrowToAi @11 (name :Text) -> (client :FormSource);
  # Pattern: Proxy (protection) with attenuation - a NEW capability bound to the narrowed (AI) seat of the same service. `name` is a
  # checked AI name (a text the receiving end validates; a name it does not accept is `bad-arguments`). The connection that carries
  # the call keeps its seat: nothing is swapped, so the caller drops the wide client and keeps the returned one; "stays narrowed" holds
  # by construction, because the narrowed seat has no call that leads back to a wider one.
  #   - Called on a narrowed client, it only narrows again: the same `name` answers an equal narrowed client, another name is refused
  #     (`forbidden`). It never answers a client that may do more than the one asked.
  #   - A host that does not support it answers a refusal: `form-source-unsupported` 501 (an RPC exception, as at `tree`; the generated
  #     default of a server that does not know the method is "unimplemented", which a caller reads the same way).
  #   - Added at the end (ordinal 11): an older service never has it and an older caller never sends it.
  #   method        kind          status
  #   narrowToAi    unsupported   501
  #   narrowToAi    bad-arguments 400   (the name)
  #   narrowToAi    forbidden     403   (another name on a narrowed client; a seat that may not be narrowed)

  invokeWithBlob @12 (command :Text, record :Text, args :List(Value), expect :Text, step :StepRef, kind :Text, activity :Text, trail :List(Frame), source :Common.Blob)
           -> (failed :Bool, problem :Common.Problem, result :WriteResult, conflict :Conflict);
  # Pattern: Command + Pull - `invokeBy` WITH bytes the CALLER serves as a `Common.Blob` capability (the precedent for a client-served
  # capability is `watch(sink :ChangeSink)`). Everything said at `invokeBy` holds (door rights by command key, `expect` and `step`, the
  # change record, the audit); the door checks the command key and the rights BEFORE the first read from `source`. The service asks
  # `size` first, counts what it reads (a source may lie), ends at its own total and per-read time limits, refuses a source that
  # answers more bytes than it declared, and keeps nothing when the source fails part-way. A caller serves only bytes it may give away.
  #   - Added at the end (ordinal 12): an older service answers `unimplemented`, which the caller reads as "unsupported" (501).
  #   method          kind          status
  #   invokeWithBlob  unsupported   501   (a module that takes no bytes; the Rust default)
  #   invokeWithBlob  too-large     413   (declared or counted size over the limit)
  #   invokeWithBlob  rejected       422   (the source failed, stalled or lied)
}
