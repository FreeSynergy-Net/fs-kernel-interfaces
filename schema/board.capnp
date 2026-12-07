# board contract — DRAFT 0.1 (2026-12-07)
#
# STATUS: DRAFT. Owner module: board (fs-module-board). Lives in fs-interfaces (ADR 0045). No provider yet.
#
# A board is a STORED ARRANGEMENT of objects of any kind, never a container (ADR draft "the board is its own module"): which objects,
# in which columns, in which hand order, with which limits. It holds references (kind + id), never the objects. A card stays in its
# module, can be on any number of boards, and deleting a board deletes no card.
# Standard (B-1): no open exchange format for kanban boards exists. A stored board is an AS2 `Collection` of references with our terms
# `Board`, `Column`, `place`, `sources` - not an `OrderedCollection` (one stored list). On export each column is one
# `OrderedCollection` whose `orderedItems` are derived from the stored places.
#
# It replaces `interface Boards` of tasks.capnp, which stays served until fs-tasks points to the board module (Strangler Fig).
# The Rust side of the two variation points (`CardSource`, `ColumnSource`) is `fs_interfaces::board`.
#
# Evolution rules (Cap'n Proto): never renumber or remove fields/methods; only append.
#
# Reasons of a failed call start with `rejected:` (the request is not valid) or `conflict:` (the revision moved); nothing is written then.
#
# Rights (module `board`; every answer is for THIS asker): a card the asker may not see is ABSENT - not an empty card, not in
# `order`, not in a layout, not counted, not part of `overLimit`. A write never removes the place of a card its caller cannot see.

@0xcce1485de3d4b9c5;

using C = import "common.capnp";
using Uuid = C.Uuid;
using Envelope = C.Envelope;
using ConditionSpec = C.ConditionSpec;

# A card is a reference, never the object.
struct CardRef {
  kind @0 :Text;                  # the kind of the object, the name of its type description (`Task`)
  id   @1 :Text;                  # its identity in the module that owns the kind
}

# Which objects are on the board, and which of their fields picks the column.
struct Source {
  kind   @0 :Text;                # one kind of object
  filter @1 :ConditionSpec;       # which of them (the `where` shape of the object model); unset = every one
  by     @2 :Text;                # the ONE field of this kind whose value picks the column (field name of the owner module)
}

struct Column {
  id     @0 :Text;
  name   @1 :Text;
  limit  @2 :UInt32;              # the most cards the column should hold; 0 = no limit. More is reported by the layout, never refused
  values @3 :List(Text);          # the values of `by` whose cards stand in this column unless they were placed elsewhere
}

# The placed cards of one column, top to bottom.
struct Placement { column @0 :Text; cards @1 :List(CardRef); }

struct Board {
  envelope @0 :Envelope;          # the board as an object (id, name, times); AS2 type `Collection`
  name     @1 :Text;
  sources  @2 :List(Source);      # which objects are on it; placed cards are on it too
  columns  @3 :List(Column);      # left to right
  order    @4 :List(Placement);   # only columns that hold placed cards
  revision @5 :UInt64;            # changes at every write (for editColumns); compare for equality only, it is no counter
}

# A column with the cards in it now: the placed ones first, then those whose value puts them there.
struct ColumnLayout {
  column    @0 :Column;
  cards     @1 :List(CardRef);    # top to bottom
  overLimit @2 :Bool;             # more cards than the limit says (false without a limit); a report, never a refusal
}

struct BoardLayout { columns @0 :List(ColumnLayout); }

interface Boards {
  # `sources`: the list is the shape of the contract from the start; a provider that serves only ONE entry refuses more with
  # `rejected:` and a reason that says so. `columns` empty = the standard columns the provider has for this kind; without such
  # columns the call fails with `rejected:`.
  create      @0 (name :Text, sources :List(Source), columns :List(Column)) -> (board :Board);                 # board.create
  list        @1 () -> (boards :List(Board));                                                                 # board.open; by name
  layout      @2 (id :Uuid) -> (layout :BoardLayout);                                                         # board.open; the columns with their cards now
  # Replaces the columns (and so their limits) and the placed cards the caller can see, only if the board still has `revision`;
  # otherwise `conflict:`. A board that is not valid (no column, a column id empty or twice, a card placed twice or in a column
  # that does not exist) fails with `rejected:`.
  editColumns @3 (id :Uuid, revision :UInt64, columns :List(Column), order :List(Placement)) -> (board :Board);   # column.create, column.limit
  # Places `card` in `column` at `index` (counted in the cards the caller sees; negative or larger than the column = at the end) and
  # takes it out of any other place on this board. A full column does not refuse it. An unknown column fails with `rejected:`.
  # Only the board is written; the field `by` of the card is not changed.
  moveCard    @4 (id :Uuid, card :CardRef, column :Text, index :Int32) -> (board :Board);                     # card.move
}
