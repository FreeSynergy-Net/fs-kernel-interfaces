//! The arguments of a tool call are checked by the SAME record check the doors use, before any rule is asked.
//!
//! Pattern: Adapter over `TypeDescription::check_record` of fs-kernel-types (the one flow the admin frontend and the programs'
//! own `check` commands share): unknown field, missing, too many, wrong type. No args type of our own: the arguments stay the
//! `module::Value` list of an `Invocation`. Model arguments are untrusted.

use std::collections::BTreeMap;

use fs_kernel_interfaces::module::Value;
use fs_kernel_types::{BasicRules, CommandDescription, RecordProblem, TypeDescription};

use crate::codes::ToolRefusal;

/// The reason code of a record problem. Anything this version does not know is `BadValue` (fail closed).
fn refusal_of(problem: RecordProblem) -> ToolRefusal {
    match problem {
        RecordProblem::UnknownField => ToolRefusal::UnknownParam,
        RecordProblem::Missing => ToolRefusal::MissingParam,
        RecordProblem::NotMultiple => ToolRefusal::TooManyValues,
        _ => ToolRefusal::BadValue,
    }
}

/// Check `args` against the declared input of `command`; the checked arguments carry the canonical text of each value.
///
/// # Errors
/// The first problem as a [`ToolRefusal`]: `unknown-param`, `missing-param`, `too-many-values`, `bad-value`.
pub fn check_arguments(
    rules: &BasicRules,
    command: &CommandDescription,
    args: &[Value],
) -> Result<Vec<Value>, ToolRefusal> {
    let mut record: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for value in args {
        if !value.text_map.is_empty() {
            return Err(ToolRefusal::BadValue);
        }
        record
            .entry(value.path.clone())
            .or_default()
            .push(value.text.clone());
    }
    let mut description = TypeDescription::new("tool-input", "llm", "", "");
    description.fields.clone_from(&command.input);
    if let Some(issue) = description.check_record(rules, &record).into_iter().next() {
        return Err(refusal_of(issue.problem));
    }
    let mut checked = Vec::new();
    for value in args {
        if value.text.trim().is_empty() {
            continue;
        }
        let canonical = description
            .check_value(rules, &value.path, &value.text)
            .map_err(refusal_of)?;
        checked.push(Value::new(&value.path, &canonical));
    }
    Ok(checked)
}
