//! The parent of all objects: persons, AIs, legal entities, machines (the actors) and every other module object.
//!
//! Pattern: Layer Supertype with Template Methods (default methods) - identity and kind are the only things an object must say;
//! executing a command and giving a tree are written ONCE here and serve every kind. Deviation: no inheritance and no state in the
//! parent; and it never grows: a new function is a new command object ([`Handler`](super::Handler)) of the module, not a new method here.

use fs_types::TypeProblem;
use fs_types::contract_name::{CheckedName, CommandKey, KindName};

use crate::module::Applied;

use super::{Command, CommandKey, Dispatch, KindName, Node, Reply, TreeAsk};

/// Pattern: Layer Supertype - what every object is: an identity and a kind. Everything else is a command or a tree.
pub trait Object {
    /// The identity: the IRI of the object (`urn:uuid:...` locally, `https://...` for a foreign one).
    fn id(&self) -> &str;

    /// The kind: the name of its `fs_types::TypeDescription` (`Person`, `Group`, `Task`).
    fn kind(&self) -> &KindName;

    /// A command of this object's kind on this object: `activity` is the AS2 type, `key` the contract key.
    fn command(&self, activity: &str, key: &CommandKey) -> Command {
        Command::new(self.kind().clone(), activity, key).on(self.id())
    }

    /// [`Object::kind`] as a checked name; new code asks this one.
    ///
    /// # Errors
    /// The kind this object says is no [`KindName`].
    fn kind_name(&self) -> Result<KindName, TypeProblem> {
        KindName::parse(self.kind())
    }

    /// [`Object::command`] with the key as an object; new code calls this one.
    fn command_keyed(&self, activity: &str, key: &CommandKey) -> Command {
        self.command(activity, key.as_str())
    }

    /// Execute `command` on this object (kind and record are set from the object, whatever the caller wrote).
    fn execute<'a>(&self, bus: &'a dyn Dispatch, mut command: Command) -> Reply<'a, Applied> {
        self.kind().clone_into(&mut command.kind);
        command.what.record = Some(self.id().to_owned());
        bus.send(command)
    }

    /// The tree from this object as root. `ask` says how deep and which fields; kind and root are set from the object.
    fn to_tree<'a>(&self, bus: &'a dyn Dispatch, mut ask: TreeAsk) -> Reply<'a, Node> {
        self.kind().clone_into(&mut ask.kind);
        self.id().clone_into(&mut ask.root);
        bus.tree(ask)
    }
}

/// Pattern: Value Object - an object known only by reference (from a page, a tree, another module). It is a full [`Object`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ObjectRef {
    kind: KindName,
    id: String,
}

impl ObjectRef {
    /// The object `id` of `kind`.
    #[must_use]
    pub fn new(kind: KindName, id: &str) -> Self {
        Self {
            kind,
            id: id.into(),
        }
    }
}

impl Object for ObjectRef {
    fn id(&self) -> &str {
        &self.id
    }

    fn kind(&self) -> &KindName {
        &self.kind
    }
}
