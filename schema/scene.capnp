# Contract `scene` — the split mode of the 3D engine: the wire form of the two Rust traits `FrameSource` (crate fs-kernel-scene-frame)
# and `Stage` (crate fs-kernel-scene-stage), served by an engine in its own process and used by a proxy in the host.
#
# STATUS: DRAFT (ADR 0045). Not reviewed: nothing is built on it before the review. Owner: the scene runner (tool `fs-scene-runner`).
# Consumers so far: none (planned: the proxy in the host and the runner).
#
# The traits are the source of truth: same method names, same data, same errors. A change of a trait is appended here.
# Which way a program takes (`linked` or `process`) is the link plan of the manifest (part `scene`), not part of this file; the graphics
# backend of the host is an argument of the runner process, not a call. Version and orderly stop: `Control` of `common.capnp`, served
# next to `Engine` as next to every program's capability.
#
# * One socket (Windows: named pipe) per engine process, in the user's runtime dir with mode 0600; the host starts the process and it
#   accepts exactly one connection. It gets no way to send commands and no store access: it only draws what it is sent.
# * The engine process ends when the socket closes. An engine exit, a broken line or an RPC exception is `FrameError::Lost` for the host.
# * One round trip per picture: `frame` answers the finished picture together with the anchors and the signals of that step. The proxy
#   keeps them and answers `Stage::anchors` and `Stage::signals` of the host from them. A signal is delivered exactly once, in a `frame`
#   answer or in a `signals` answer. A `frame` that fails takes no signal out of the engine.
# * `release` and `close` have no answer in the trait; the proxy need not wait for theirs (calls on one connection stay in order).
# * A proxy passes on only the offers of `exports` whose reach is `sameMachine`.
#
# Errors. `open` and `frame` answer `FrameError` as a union (first member `lost`, so an empty answer reads as a failure). `show` and
# `change` answer a `Refusal` of the object model the way `FormSource.invoke` does: `failed`, `problem` (type `form-source-<kind>`,
# `status`, `detail`; the kinds of a stage are `unsupported` 501, `not-found` 404, `invalid` 422) and `conflict` (set only if the
# refusal has one). An RPC exception means the line or the engine is broken, never a refusal.
#
# OS handles of a `SwapSet` (BufferTicket::handles):
# * Unix: they are NOT in the message. They are the ancillary data (`SCM_RIGHTS`) of the `open` answer: all handles of buffer 0 in
#   order, then those of buffer 1, and so on. `BufferTicket.descriptors` says how many belong to each ticket. They arrive no later
#   than the last byte of the answer. The receiver owns them; if their number differs from the sum of the counts, it closes all of
#   them and the stream is lost.
# * Windows: the engine duplicates each handle into the host process (`DuplicateHandle`) and writes the value that is valid THERE
#   into `BufferTicket.handleValues`. The receiver owns them.
# * `cpu-shared` across processes: one handle per buffer (`memfd`; Windows: file mapping), ticket fields `stride` and `size`; both
#   sides map it once per swap set.
#
# Limits. The other end is a separate process: BOTH sides read everything as foreign data and check these before they allocate or
# apply anything (checked arithmetic). Nothing is cut short and nothing is applied in part. A host that is sent something over a
# limit treats the engine as lost. How `show` and `change` answer a tree over a limit is NOT decided here (the trait has no refusal
# for it).
# * a message: at most `maxMessageWords` (the traversal limit of the reader); the nesting limit stays at the library default (64)
# * a tree: at most `maxTreeDepth` levels below its root; at most `maxNodes` nodes in one `show` or in all `put`s of one `change`;
#   per node at most `maxValues` values and `maxValues` hidden fields
# * every text (and `FrameError` texts, `Problem.detail`): at most `maxTextBytes` bytes
# * lists: `maxOffers` offers, `maxDeviceKeyBytes` device key, `maxInputs` inputs per tick, `maxChanges` changes, `maxNodes` anchors,
#   `maxSignals` signals per answer (the engine keeps the rest for the next answer, oldest first), `maxValues` values per signal
# * a swap set: `minBuffers` to `maxBuffers` buffers, `maxTicketFields` fields and `maxHandlesPerBuffer` handles per ticket (so at
#   most maxBuffers * maxHandlesPerBuffer descriptors in the ancillary data: size the control buffer for it, treat a truncated
#   control message as lost); `spec.size` sides 1 to `maxSide`; every number of a ticket is checked against `spec` before mapping
# * a buffer index is below the number of buffers of the open set; `Duration.nanos` is below 1000000000; a number that is not finite
#   (input, anchor) drops that element
#
# Evolution rules: only append, never renumber.
@0x82fc0b2105107f39;

using C = import "common.capnp";
using F = import "formsource.capnp";

const maxMessageWords     :UInt32 = 2097152;    # 16 MiB
const maxTreeDepth        :UInt32 = 16;
const maxNodes            :UInt32 = 10000;
const maxValues           :UInt32 = 64;
const maxTextBytes        :UInt32 = 65536;
const maxOffers           :UInt32 = 32;
const maxDeviceKeyBytes   :UInt32 = 64;
const maxInputs           :UInt32 = 1024;
const maxChanges          :UInt32 = 10000;
const maxSignals          :UInt32 = 4096;
const minBuffers          :UInt32 = 2;
const maxBuffers          :UInt32 = 3;
const maxTicketFields     :UInt32 = 16;
const maxHandlesPerBuffer :UInt32 = 4;
const maxSide             :UInt32 = 16384;

# ---- scene-frame ----

# Pattern: Value Object - `std::time::Duration`.
struct Duration {
  seconds @0 :UInt64;
  nanos   @1 :UInt32;
}

# Pattern: Value Object - `FrameSize`, physical pixels.
struct FrameSize {
  width  @0 :UInt32;
  height @1 :UInt32;
}

# Pattern: Value Object - `PixelFormat`. A value the reader does not know cannot be served.
enum PixelFormat {
  rgba8UnormSrgb @0;
  bgra8UnormSrgb @1;
  rgba16Float    @2;
}

# Pattern: Value Object - `FrameSpec`.
struct FrameSpec {
  size       @0 :FrameSize;
  format     @1 :PixelFormat;
  scaleMilli @2 :UInt32;
  alpha      @3 :Bool;
}

# Pattern: Value Object - `Reach`.
enum Reach {
  sameProcess @0;
  sameMachine @1;
}

# Pattern: Value Object - `TransportOffer`. The transport id is a text, not an enum: a new way is a new name.
struct TransportOffer {
  id    @0 :Text;
  reach @1 :Reach;
  union {                                  # `Option<DeviceKey>`
    noDevice  @2 :Void;
    deviceKey @3 :Data;                    # only compared for equality
  }
}

# Pattern: Data Transfer Object - `TicketField`.
struct TicketField {
  name  @0 :Text;
  value @1 :UInt64;
}

# Pattern: Data Transfer Object - `BufferTicket`; its handles as said at the top of this file.
struct BufferTicket {
  fields @0 :List(TicketField);
  union {
    descriptors  @1 :UInt8;                # Unix: how many handles of the ancillary data are this ticket's; 0 = none
    handleValues @2 :List(Int64);          # Windows: `RawOsHandle` values, valid in the receiving process
  }
}

# Pattern: Data Transfer Object - `SwapSet`. The position of a ticket is its buffer index.
struct SwapSet {
  transport @0 :Text;
  spec      @1 :FrameSpec;                 # what was really allocated
  buffers   @2 :List(BufferTicket);
}

# Pattern: Value Object - `SceneInput`.
struct SceneInput {
  union {
    pointerLeft   @0 :Void;
    pointerMoved  :group {
      x @1 :Float32;
      y @2 :Float32;
    }
    pointerButton :group {
      button @3 :UInt8;
      down   @4 :Bool;
    }
    wheel         :group {
      dx @5 :Float32;
      dy @6 :Float32;
    }
    key           :group {
      code @7 :Text;
      down @8 :Bool;
    }
    focus         @9 :Bool;
  }
}

# Pattern: Value Object - `Tick`.
struct Tick {
  delta @0 :Duration;
  input @1 :List(SceneInput);
}

# Pattern: Value Object - `FrameReady`.
struct FrameReady {
  buffer    @0 :UInt8;                     # `BufferIndex`
  seq       @1 :UInt64;                    # `FrameSeq`
  sceneTime @2 :Duration;
}

# Pattern: Value Object - `FrameError`, one member per variant. A member the reader does not know counts as `lost`.
struct FrameError {
  union {
    lost              @0 :Text;
    noCommonTransport @1 :Void;
    unsupported       :group {
      transport @2 :Text;
      why       @3 :Text;
    }
    notOpen           @4 :Void;
    noFreeBuffer      @5 :Void;
    unknownBuffer     @6 :UInt8;
  }
}

# Pattern: Result Object - `Result<SwapSet, FrameError>`.
struct OpenAnswer {
  union {
    error   @0 :FrameError;
    swapSet @1 :SwapSet;
  }
}

# ---- scene-stage ----
# The tree is `Node` of `formsource.capnp` (`object::Node`), values are its `Value` (`module::Value`).

# Pattern: Command - `SceneChange`. A member the reader does not know is not applied.
struct SceneChange {
  union {
    remove :group {
      id @0 :Text;
    }
    put    :group {
      parent @1 :Text;                     # empty = the root of the shown tree
      node   @2 :F.Node;
    }
  }
}

# Pattern: Value Object - `Signal`.
struct Signal {
  key    @0 :Text;
  node   @1 :Text;
  of     @2 :Text;
  other  @3 :Text;
  values @4 :List(F.Value);
}

# Pattern: Value Object - `Anchor`.
struct Anchor {
  node     @0 :Text;
  x        @1 :Float32;
  y        @2 :Float32;
  distance @3 :Float32;
  inSight  @4 :Bool;
}

# Pattern: Value Object - one picture with what the stage says about the same step.
struct Step {
  ready   @0 :FrameReady;
  anchors @1 :List(Anchor);
  signals @2 :List(Signal);
}

# Pattern: Result Object - `Result<FrameReady, FrameError>`, the picture carried in its `Step`.
struct FrameAnswer {
  union {
    error @0 :FrameError;
    step  @1 :Step;
  }
}

# Pattern: Remote Proxy - the engine object (`FrameSource` and `Stage`) in another process; the caller cannot tell it from a linked one.
# Deviation: `frame` also carries anchors and signals, to keep one round trip per picture.
interface Engine {
  exports @0 () -> (offers :List(TransportOffer));
  open    @1 (spec :FrameSpec, accepted :List(TransportOffer)) -> (answer :OpenAnswer);
  frame   @2 (tick :Tick) -> (answer :FrameAnswer);
  release @3 (buffer :UInt8) -> ();
  close   @4 () -> ();
  show    @5 (scene :F.Node) -> (failed :Bool, problem :C.Problem, conflict :F.Conflict);
  change  @6 (changes :List(SceneChange)) -> (failed :Bool, problem :C.Problem, conflict :F.Conflict);
  signals @7 () -> (signals :List(Signal));
  anchors @8 () -> (anchors :List(Anchor));
}
