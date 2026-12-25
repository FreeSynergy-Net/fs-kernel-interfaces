# fs-vault contract: a secret by reference – DRAFT 0.1 (2026-11-30, TS-0 of the vault plan)
#
# STATUS: DRAFT, PROVISIONAL. Owner program: fs-vault (not built yet). Lives in fs-interfaces (ADR 0045). Consumers so far: none.
# Plan: .scratch/vault-plan/SCHNITT.md (2a, 2b, 2c). Interface first: the contract is here, the service comes after.
#
# Pattern: Proxy – a module keeps only a `SecretId`; the value is handed out by the vault alone, and only to the permitted
# runner at the moment of use (`lease`).
#
# Rules of this file:
# * A secret is a value plus metadata. The metadata (`EntryMeta`) is an AS2 object and can be read, listed and logged; the
#   value never is part of it. No field of `EntryMeta` carries a value, and none ever will.
# * The value travels in exactly three places, each a `Data` field marked `$Cli.secret`: `SecretInput.submit` (from the secret
#   field of a form to the vault), `Lease.material` (from the vault to the permitted runner) and `Vault.showOnce` (from the
#   vault to the secret display of the forms, once, for a person). Nowhere else: not in `FormSource`, `invoke`, `changes`,
#   a history row, a log line, an error text, an export.
# * No method of this file is ever an MCP tool: the switch of the vault is the type `Never` (ADR 0054, addendum 2 (c)), the
#   marks in `fs-mcp/marks/vault.toml` say `excluded`, and the test "the vault gives nothing out" pins both.
# * "Only a person" for `showOnce` is a promise of this contract only: it is enforced by fs-module-vault (TS-2) and fs-forms (TS-3), not by this file.
# * The vault checks the peer identity (trusted path) before every method. The vault keeps values away from programs that do not ask for them and from AI helpers that run as another user. An AI or bot program running as your own OS user can read what you unlock: there is no border between programs of one OS user yet, and separation comes later.
# * `forget` is logical at once and physical after the next key run (ADR 0108 E3); the answer does not claim more.
# * `lock` is the end of the vault process: the key is dropped (zeroize), the store is closed and the service stops; the next connection starts it anew and it fetches the key again. So there is no `unlock` in this contract.
# * Order of reading an answer of `lease` (and of `showOnce`, `confirm`): the caller checks `problem` FIRST; only when it is not set is `lease` (or `value`) present. A refused `lease` has an empty `lease` field. Methods without a `problem` field refuse with an RPC error.
# * `list(owner)`: `owner` must be the IRI of the vault's own person ("me", resolved by the service). It is never chosen by the caller; any other owner is refused with the RPC error `not-owner`.
#
# * V0-a (0.7.2, additive; Pattern: Capability + Null Object): the root `Vault` hands out NOTHING by itself. `introduce` (@13) turns an
#   introduction (`VaultAccessSpec`) into ONE `VaultAccess` for that connection; a second `introduce` on the same connection is
#   refused. Every value method of the root (@0..@12 except `lock` @8) answers `no-access` from now on (a behaviour change of this
#   DRAFT, named in CHANGELOG; no ordinal is renumbered or reused), and the same work is done through `VaultAccess`, which asks the
#   vault rules before it acts. `lock` stays on the root because locking fails closed.
# * Honest limit: the host that calls `introduce` is believed as far as it is introduced; there is no border between programs of
#   one OS user. A spec is text, parsed ONCE at the vault's edge into a typed access kind and looked up in the vault's own read of
#   the installed catalog; an unknown package, part or kind is refused and no access is made. Consent (`allow`) is written only
#   through a fs-vaults field access of a person themselves, never through the access that wants it.
#
# Evolution rules (Cap'n Proto): never renumber or remove fields/methods; only append. The old methods with a clear-text
# secret in streaming, messenger and surveys stay as they are; the vault adds methods with a `SecretId` next to them.

@0xb5f4419e2b96c571;

using C = import "common.capnp";
using Uuid = C.Uuid;
using Timestamp = C.Timestamp;
using Cli = import "/capnpc_cli.capnp";   # the marks of the generators of tools and command lines (`$Cli.secret`)

# Pattern: Value object – the stored reference to an entry, a UUIDv7 (ADR 0027) that says nothing about the value.
# Rust: `fs_types::SecretId`.
struct SecretId { id @0 :Uuid; }

# Pattern: State – an entry moves only along fixed steps: active -> rotating -> active, active <-> disabled, any -> forgotten;
# `forgotten` is the end (the entry stays as a tombstone, its value is gone logically).
enum EntryState {
  active    @0;
  disabled  @1;                  # no lease and no showOnce until `enable`
  rotating  @2;                  # a new value was asked for; the old one is wiped after `confirm`; `cancelRotate` wipes the new one and keeps the old
  forgotten @3;
}

# The metadata of an entry: the AS2 side. Never the value, never a hash or a prefix of it.
struct EntryMeta {
  id      @0 :SecretId;
  kind    @1 :Text;              # `password`, `token`, `stream-key`, `api-key`, `s3-credentials`, `device-key`, `oauth-client`, `store-key`; an open list (ADR 0067 section 1)
  label   @2 :Text;              # what the person calls it
  owner   @3 :Text;              # IRI of the person (PersonRef.id)
  allowed @4 :List(Text);        # ids of the programs (identity of the trusted path) that may lease it
  state   @5 :EntryState;
  created @6 :Timestamp;
  rotated @7 :Timestamp;         # unixMillis 0 = never rotated
  shown   @8 :Bool;              # `showOnce` was used; it works only while this is false
}

# Pattern: Capability object – handed out by the vault to the secret field of the forms only. The value goes field -> vault
# and never through `FormSource`, `invoke` or `changes`.
interface SecretInput {
  # Stores the value. The first call returns the id; a second call on the same capability is refused (one capability, one value).
  submit @0 (value :Data $Cli.secret) -> (id :SecretId, pending :PendingInput);
}

# Pattern: Capability object – the right to CANCEL one entry a dialog made and nobody has claimed yet. Returned by `submit`, held only by the
# adapter of that dialog; holding it proves this connection made the entry (no id lookup, nobody cancels by guessing an id).
interface PendingInput {
  # Wipes the entry; only while it is still `pending` (never after a claim or expiry); the answer is the same whatever the state.
  cancel @0 () -> (problem :C.Problem);
}

# Pattern: Capability object (with RAII) – issued by the vault for ONE use and only for the permitted peer; dropping it ends it.
interface Lease {
  # The value, for the handshake. The caller wraps it in `fs_types::Secret` at once and drops it afterwards.
  material @0 () -> (value :Data $Cli.secret);
  release  @1 () -> ();
}

# Pattern: Proxy – the one door to the values (the interface head, see the top of this file).
interface Vault {
  # --- put in
  # The person types the value into a secret field of a form: the vault returns the capability for that field.
  input    @0 (kind :Text, label :Text, allowed :List(Text)) -> (field :SecretInput);
  # The vault makes the value itself (random bytes) and nobody sees it; the entry is used by `lease`.
  generate @1 (kind :Text, label :Text, allowed :List(Text), bytes :UInt16) -> (id :SecretId);

  # --- use without reading it out
  # Checks the peer identity against `EntryMeta.allowed` and the state `active`. `problem` is set when refused (no lease then).
  # `purpose` says why the lease is asked: 1 to 3 words joined by dots (`deploy.broadcast-start`), each `[a-z][a-z0-9-]*` with at most 24
  # characters, at most 64 in all, and never a run of 16 or more hex digits. A naming contract for the caller, not a proof: a caller
  # must never put a value here (fs-vault `meta.rs`, `Purpose`).
  lease    @2 (id :SecretId, purpose :Text) -> (lease :Lease, problem :C.Problem);

  # --- show once (only the secret display of the forms, only a person, only while `shown` is false)
  showOnce @3 (id :SecretId) -> (value :Data $Cli.secret, problem :C.Problem);

  # --- rotate: same id, new value; the old one is wiped after `confirm`
  rotate   @4 (id :SecretId) -> (field :SecretInput);
  confirm  @5 (id :SecretId) -> (problem :C.Problem);

  # --- lock and unlock one entry; `lock` is the quick lock of the whole vault (ADR 0108 E10): the key leaves the memory
  disable  @6 (id :SecretId) -> ();
  enable   @7 (id :SecretId) -> ();
  lock     @8 () -> ();

  # --- forget: logically gone now, physically after the next key run (ADR 0108 E3)
  forget   @9 (id :SecretId) -> ();

  # --- read without the value
  meta     @10 (id :SecretId) -> (meta :EntryMeta);
  list     @11 (owner :Text) -> (items :List(EntryMeta));

  # --- give up a rotation (appended @12, nothing renumbered)
  # Pattern: Command (the undo of `rotate`). Rotating -> active with the OLD value kept, the pending one wiped. Without it an entry whose
  # `submit` never comes would stay in `rotating` for good. Only a person, like `rotate`.
  cancelRotate @12 (id :SecretId) -> ();

  # --- the introduction (V0-a, appended @13): the ONE way to a `VaultAccess`; once per connection, a second call is refused.
  introduce @13 (spec :VaultAccessSpec) -> (access :VaultAccess, problem :C.Problem);
}

# ---------------------------------------------------------------------------------------------------------------------------
# V0-a (appended; ordinals only grow). The value methods of `Vault` @0..@12 (except `lock` @8) answer `no-access`; use `VaultAccess`.

# Pattern: Value Object (wire form of an introduction) - text from the host, a KEY and never the facts: the vault parses it once
# into a typed kind and resolves it itself (it never believes a name for what it may do). `kind`: `person-field` (`package`, `part` = the
# form field of that package) or `runner` (`package` = the module, `part` empty). An unknown kind is refused.
struct VaultAccessSpec {
  kind    @0 :Text;
  package @1 :Text;
  part    @2 :Text;
}

# Pattern: Capability + Proxy - what ONE introduced connection may ask. Every method is decided by the vault rules first; a refusal
# is a `problem` whose code comes from a closed set (`no-access`, `not-yet`, `lease-used`, `mismatch`, `bad-input`, `locked`, `too-many-inputs`):
# no label, no kind, no id, no engine text. Check `problem` FIRST (as at `lease`).
interface VaultAccess {
  lease        @0 (id :SecretId, purpose :Text) -> (lease :Lease, problem :C.Problem);
  input        @1 (kind :Text, label :Text, targetDoor :Text, targetCommand :Text) -> (field :SecretInput, problem :C.Problem);   # the target (both empty = none) is the receiving module's door and command, from the form's declaration
  showOnce     @2 (id :SecretId) -> (value :Data $Cli.secret, problem :C.Problem);
  generate     @3 (kind :Text, label :Text, bytes :UInt16) -> (id :SecretId, problem :C.Problem);
  rotate       @4 (id :SecretId) -> (field :SecretInput, problem :C.Problem);
  confirm      @5 (id :SecretId) -> (problem :C.Problem);
  cancelRotate @6 (id :SecretId) -> (problem :C.Problem);
  disable      @7 (id :SecretId) -> (problem :C.Problem);
  enable       @8 (id :SecretId) -> (problem :C.Problem);
  forget       @9 (id :SecretId) -> (problem :C.Problem);
  meta         @10 (id :SecretId) -> (meta :EntryMeta, problem :C.Problem);
  list         @11 () -> (items :List(EntryMeta), problem :C.Problem);   # the vault's own person; there is no `owner` to choose
  # The consent write (VA-M4): `access` is the NAME of an access kind (`runner:fs-module-broadcast`, `field:fs-broadcast/stream-key`),
  # never a program path. Exists only for a fs-vaults field access of a person themselves.
  allow        @12 (id :SecretId, access :Text) -> (problem :C.Problem);
  # Change how the vault itself is opened (today: a new password under the passphrase way; an act on the vault, no entry). The NEW password never goes over this call: the service asks
  # for it itself, twice, at its own prompt. Exists only for a fs-vaults field access of a person themselves, and only under the way that
  # has a password (the passphrase way); else refused as `no-access`.
  changeWay    @13 () -> (problem :C.Problem);
  # The receiving module's door takes a secret a dialog of the person typed for it (appended @14, `input` with a target @1-@2 below).
  # Succeeds ONCE and only when: the claiming door is the target the entry was bound to, the owner is the stamped person, the command was
  # started by that person themselves, the entry is `pending`. Everything else answers like an unknown id. Absent for AI, bot and run seats.
  claimInput   @14 (id :SecretId, command :Text) -> (problem :C.Problem);   # `command` = the command key the host's door stamped (the stamp itself never crosses the socket); the vault compares it with the target the entry was bound to
}
