//! A patch can name the calendar an appointment moves to: `apply_to` sets it, `merge` lets the newer patch win, and a patch that
//! does not name a calendar leaves it alone.
//!
//! Pattern: Contract test (additive field of `AppointmentPatch`).

use fs_kernel_events::draft::AppointmentPatch;
use fs_kernel_events::ids;
use fs_kernel_events::patch::merge;
use fs_kernel_events::sample_items::appointments;

#[test]
fn a_named_calendar_moves_the_appointment_and_no_name_leaves_it() {
    let (_, mut appt) = appointments().remove(0);
    let before = appt.calendar;
    AppointmentPatch::default().apply_to(&mut appt);
    assert_eq!(appt.calendar, before, "no calendar named: unchanged");
    let target = ids::object_id(99);
    assert_ne!(target, before);
    let moved = AppointmentPatch {
        calendar: Some(target),
        ..AppointmentPatch::default()
    };
    moved.apply_to(&mut appt);
    assert_eq!(appt.calendar, target);
}

#[test]
fn the_newer_patch_wins_the_calendar_and_the_older_one_survives_alone() {
    let (a, b) = (ids::object_id(11), ids::object_id(12));
    let older = AppointmentPatch {
        calendar: Some(a),
        ..AppointmentPatch::default()
    };
    let newer = AppointmentPatch {
        calendar: Some(b),
        ..AppointmentPatch::default()
    };
    assert_eq!(merge(&older, &newer).calendar, Some(b));
    assert_eq!(
        merge(&older, &AppointmentPatch::default()).calendar,
        Some(a)
    );
}
