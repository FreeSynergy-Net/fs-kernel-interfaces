//! All rows of the table and the methods that named rules cover instead.
//!
//! Pattern: Registry.

use super::methods::Method;
use super::model::Row;
use super::{rows_a, rows_b};

/// All rows of the table.
#[must_use]
pub fn rows() -> Vec<Row> {
    let mut v = rows_a::ROWS.to_vec();
    v.extend_from_slice(rows_b::ROWS);
    v
}

/// Methods added after 0.7.0 (additive: `Method` and `METHODS` stay as they were): the name in the trait source and the
/// rules that cover it. The meta test counts them with `METHODS`.
pub const ADDED_METHODS: &[(&str, &[&str])] = &[
    ("stat_by_ref", &["stat.by-ref", "stat.by-ref.own-first"]),
    ("open_by_ref", &["open.by-ref"]),
    ("store_blob", &["store.blob"]),
    (
        "parent_of",
        &[
            "parent.follows-move",
            "parent.root-top",
            "place.unseen-like-missing",
        ],
    ),
    ("place_of", &["place.flips", "place.unseen-like-missing"]),
    (
        "replace",
        &[
            "replace.revision-race",
            "replace.wrong-revision",
            "replace.only-files",
        ],
    ),
];

/// Methods that are not in the table because a named rule covers them (each must be a rule of `run`, see the meta test).
pub const COVERED_BY_RULES: &[(Method, &[&str])] = &[
    (Method::Capabilities, &["caps.honest"]),
    (Method::State, &["caps.honest"]),
    (Method::Roots, &["roots.shape", "rights.manager.no-server"]),
    (Method::Watch, &["caps.honest"]),
    (Method::Scope, &["scope.generator", "scope.generator.name"]),
    (Method::Changes, &["changes.delta", "operator.log"]),
    (
        Method::ResolvePath,
        &["path.traversal", "link.never-followed"],
    ),
    (Method::BlobEntry, &["blob.range"]),
    (Method::BlobRead, &["blob.range", "file.sha256"]),
];
