# Places contract — DRAFT 0.2 (2026-12-08; 0.1 of 2026-11-06 was the fs-maps draft)
#
# STATUS: DRAFT. Owner: the module place (`fs-module-place`, kind `place`, type `Location`; cut
# CUT-calendar-place-and-date-inputs P1). fs-maps and fs-calendars are consumers, never owners. Lives in fs-interfaces
# (ADR 0045, 0050). Consumers so far: none (0 of 2).
# The module serves its records through the common module contract (FormSource, commands `place.*` in its
# `catalog/commands.json`, type description `Location` in its `catalog/types.bin`); this interface stays the typed view
# for programs that ask for places directly. The record is an AS2 `Place` (JSCalendar `Location`, RFC 8984 4.2.5, with
# a JSContact `Address`, RFC 9553, and `geo:` coordinates, RFC 5870); `geojson` is its GeoJSON view (RFC 7946), not a
# second truth. `within` comes with the area search (M3); `TileSource` is the provider port of fs-lib-tiles (M2), kept
# here unchanged. Evolution rules: never renumber or remove fields/methods; only append.

@0xd6ef645f4581a37d;

using C = import "common.capnp";
using Uuid = C.Uuid;
using Timestamp = C.Timestamp;
using Cursor = C.Cursor;
using Envelope = C.Envelope;
using SupportReport = C.SupportReport;
using T = import "/types.capnp";
using ChangeListener = C.ChangeListener;
using Subscription = C.Subscription;

struct Place {
  envelope @0 :Envelope;           # AS2 `Place` envelope
  geojson  @1 :Text;               # GeoJSON Feature (RFC 7946): the view of the record, the record is the AS2 `Place`
}

struct PlacePage { items @0 :List(Place); next @1 :Cursor; }

# Degrees, WGS84. `west > east` is not an error: the box crosses the antimeridian, it is the range
# from `west` to 180 plus the range from -180 to `east`. 180 and -180 are one meridian: a box ending at
# one also finds what touches the other. A place that is only a pole is found at every longitude.
struct BBox { west @0 :Float64; south @1 :Float64; east @2 :Float64; north @3 :Float64; }

interface Places {
  supportReport @0 () -> (report :SupportReport);
  create @1 (geojson :Text) -> (place :Place);                                   # place.create
  update @2 (id :Uuid, geojson :Text) -> (place :Place);                         # place.update
  delete @3 (id :Uuid) -> ();                                                    # place.delete
  get    @4 (id :Uuid) -> (found :Bool, place :Place);                           # place.get
  list   @5 (cursor :Cursor) -> (page :PlacePage);                               # place.list
  within @6 (box :BBox, cursor :Cursor) -> (page :PlacePage);                    # no command yet
  findByName @7 (term :Text, cursor :Cursor) -> (page :PlacePage);               # place.search
  subscribe  @8 (listener :ChangeListener) -> (subscription :Subscription);      # no command yet
  tiles      @9 () -> (source :TileSource);                                      # no command yet: a program has one socket, this is the way to its tiles
  # The data types the owner serves (`Location`) and what can be done with them (ADR 0066), for a generated frontend.
  types      @10 () -> (catalog :T.TypeCatalog);
}

# ---- Provider interface: where map tiles come from. PMTiles over HTTP, a file, a region package. ----

interface TileSource {
  supportReport @0 () -> (report :SupportReport);
  id   @1 () -> (id :Text);
  tile @2 (z :UInt8, x :UInt32, y :UInt32) -> (found :Bool, mvt :Data);          # no command yet: uncompressed MVT
}
