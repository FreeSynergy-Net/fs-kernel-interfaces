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
#   accepts exactly one connection. It gets no way to send commands and no store access: it only draws what it is sent. The host side
#   of the connection offers no bootstrap capability.
# * The engine process ends when the socket closes. An engine exit, a broken line or an RPC exception is `FrameError::Lost` for the host.
#   "Lost" below means: the host closes what it received for the stream and treats it as `FrameError::Lost`.
# * One round trip per picture: `frame` answers the finished picture together with the anchors and the signals of that step. The proxy
#   keeps them and answers `Stage::anchors` and `Stage::signals` of the host from them. Signals come oldest first, at most
#   `maxSignals` per `frame` or `signals` answer; the rest comes at the next one; none is lost or delivered twice. A `frame` that
#   fails takes no signal out of the engine.
# * A `FrameReady` that names a buffer the host still holds, or whose `seq` does not increase within the stream, is lost.
# * `release` and `close` have no answer in the trait; the proxy need not wait for theirs (calls on one connection stay in order),
#   but it must not drop the promise early (that cancels the call).
# * A proxy passes on only the offers of `exports` whose reach is `sameMachine`.
#
# Errors. `open` and `frame` answer `FrameError` as a union (first member `lost`, so an empty answer reads as a failure). `show` and
# `change` answer a `Refusal` of the object model the way `FormSource.invoke` does: `failed`, `problem` (type `form-source-<kind>`,
# `status`, `detail`; the kinds of a stage are `unsupported` 501, `not-found` 404, `invalid` 422) and `conflict` (set only if the
# refusal has one). As at `invoke`, an empty answer (`failed = false`) reads as success. `failed = true` with a problem type the
# reader does not know stays a `Refusal` with its text; the reader masks control characters; text that is not valid UTF-8 is lost.
# An RPC exception means the line or the engine is broken, never a refusal of the engine: the proxy then answers `show` and `change`
# with `unavailable` 503, and the next `frame` with `Lost`.
#
# OS handles of a `SwapSet` (BufferTicket::handles). The host never sends a handle. The host checks the type of a handle before it
# imports it.
# * Unix: they are NOT in the message. They are the ancillary data (`SCM_RIGHTS`) of the `open` answer: all handles of buffer 0 in
#   order, then those of buffer 1, and so on; `BufferTicket.descriptors` says how many belong to each ticket. At most one `open` is
#   in flight. The descriptors of an `open` answer are all those received after the previous `open` answer and no later than its
#   last byte. A descriptor received while no `open` is pending, or beyond the sum, is lost. Receive with `MSG_CMSG_CLOEXEC`; a
#   truncated control message (`MSG_CTRUNC`) is lost. Each count is at most `maxHandlesPerBuffer` and their sum equals the number
#   received. A ticket that carries `handleValues` is lost. The receiver owns the descriptors.
# * Windows: `BufferTicket.handleValues` (empty = none) holds values valid in the ENGINE process. The host, which holds the engine's
#   process handle, calls `DuplicateHandle(engineProcess, value, self, ...)` with the least access it needs and without
#   `DUPLICATE_CLOSE_SOURCE`, and checks object type and size before use; a failure is lost. The engine keeps its copies while the
#   swap set lives and NEVER gets a handle to the host process. A ticket that carries `descriptors` is lost.
# * macOS across processes, version 1: only `cpu-shared`, or the engine is linked.
# * `cpu-shared` across processes: one handle per buffer (`memfd`; Windows: file mapping), ticket fields `stride` and `size`; both
#   sides map it once per swap set. Linux: the engine seals the `memfd` with `F_SEAL_SHRINK` and `F_SEAL_GROW`; the host checks
#   `F_GET_SEALS`, and by `fstat` that the file is at least `size` bytes, with `size` at least `stride` * height, before `mmap`; else
#   lost. macOS: the same size check. Windows: the size of the section is checked with `VirtualQuery` after mapping.
#
# Limits. The other end is a separate process: BOTH sides read everything as foreign data and check these before they allocate or
# apply anything (checked arithmetic). Nothing is cut short and nothing is applied in part. A host that is sent something over a
# limit treats the engine as lost. The proxy checks the limits of `show` and `change` before it sends and answers `too-large` 413;
# an engine that receives such a message anyway answers `invalid` 422.
# * a message: at most `maxMessageWords` (the traversal limit of the reader); the nesting limit stays at the library default (64)
# * a tree: at most `maxTreeDepth` levels below its root; at most `maxNodes` nodes in one `show` or in all `put`s of one `change`;
#   per node at most `maxValues` values and `maxValues` hidden fields
# * every text (and `FrameError` texts, `Problem.detail`): at most `maxTextBytes` bytes
# * lists: `maxOffers` offers, `maxDeviceKeyBytes` device key, `maxInputs` inputs per tick, `maxChanges` changes, `maxNodes` anchors,
#   `maxSignals` signals per answer, `maxValues` values per signal
# * a swap set: `minBuffers` to `maxBuffers` buffers, `maxTicketFields` fields and `maxHandlesPerBuffer` handles per ticket (so at
#   most maxBuffers * maxHandlesPerBuffer descriptors in the ancillary data: size the control buffer for it); `spec.size` sides 1
#   to `maxSide`, and the answered `spec.size` is not larger than the asked one; every number of a ticket is checked against `spec`
#   before mapping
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
const maxTicketFields     :UInt32 = 32;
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
    handleValues @2 :List(Int64);          # Windows: `RawOsHandle` values, valid in the ENGINE process; the host duplicates them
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

# Pattern: Command - `SceneChange`. A member the reader does not know is not applied. A `remove` with an empty id is `not-found` 404.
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
