//! `run`: every rule, each on a fresh fixture.
//!
//! Pattern: Template method.

use super::fixture::{Fixture, record};
use super::{
    admin, blob, by_ref, generator, names, operator_log, place, read, replace, rights, scope, write,
};
use fs_kernel_fixture_kit::Report;

/// Run all rules. `make` builds a fresh fixture (a fresh sample world) for every rule, so no rule sees the changes of
/// another.
pub async fn run(make: &dyn Fn() -> Fixture) -> Report {
    let mut r = Report::default();
    record(&mut r, "roots.shape", read::roots_shape(&make()).await);
    record(&mut r, "list.paging", read::paging(&make()).await);
    record(&mut r, "tree.files", read::tree_files(&make()).await);
    record(&mut r, "file.sha256", read::file_sha256(&make()).await);
    record(&mut r, "blob.range", read::blob_range(&make()).await);
    record(
        &mut r,
        "scope.generator",
        scope::scope_generator(&make()).await,
    );
    record(&mut r, "scope.generator.name", generator::generator_name());
    record(&mut r, "owner.kinds", read::owner_kinds(&make()).await);
    record(
        &mut r,
        "stat.matches-list",
        read::stat_matches(&make()).await,
    );
    record(&mut r, "stat.by-ref", read::stat_by_ref(&make()).await);
    record(&mut r, "open.by-ref", blob::open_by_ref(&make()).await);
    record(&mut r, "store.blob", blob::store_blob(&make()).await);
    record(
        &mut r,
        "stat.by-ref.own-first",
        by_ref::own_first(&make()).await,
    );
    record(&mut r, "caps.honest", read::caps_honest(&make()).await);
    record(
        &mut r,
        "rights.stranger.read",
        rights::stranger_read(&make()).await,
    );
    record(
        &mut r,
        "rights.stranger.write",
        rights::stranger_write(&make()).await,
    );
    record(
        &mut r,
        "rights.member.readonly",
        rights::member_readonly(&make()).await,
    );
    record(
        &mut r,
        "rights.owner.write",
        rights::owner_write(&make()).await,
    );
    record(
        &mut r,
        "rights.trash.private",
        rights::trash_private(&make()).await,
    );
    record(
        &mut r,
        "rights.manager.no-server",
        admin::admin(&make()).await,
    );
    record(
        &mut r,
        "rights.operator.reads-all",
        admin::operator(&make()).await,
    );
    record(&mut r, "rights.bot", admin::bot(&make()).await);
    record(
        &mut r,
        "local.import-only",
        admin::local_import_only(&make()).await,
    );
    record(&mut r, "path.traversal", names::traversal(&make()).await);
    record(&mut r, "link.never-followed", names::links(&make()).await);
    record(
        &mut r,
        "conflict.never-replace",
        write::never_replace(&make()).await,
    );
    record(&mut r, "write.roundtrip", write::roundtrip(&make()).await);
    record(
        &mut r,
        "trash.restore-purge",
        write::trash_restore(&make()).await,
    );
    record(&mut r, "move.cycle-copy", write::move_copy(&make()).await);
    record(&mut r, "changes.delta", write::delta(&make()).await);
    record(&mut r, "write.cancel", write::cancel(&make()).await);
    record(
        &mut r,
        "conflict.rename",
        write::rename_conflict(&make()).await,
    );
    record(
        &mut r,
        "operator.log",
        operator_log::operator_log(&make()).await,
    );
    replace::run_rows(&mut r, make).await;
    place::run_rows(&mut r, make).await;
    super::matrix::run_rows(&mut r, make, &super::matrix::rows()).await;
    r
}
