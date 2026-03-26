use anyhow::Result;
use cliclack::confirm;

use crate::state::SelectedService;

/// Shows the current service list and asks whether to add another.
///
/// Returns `true` → loop again, `false` → proceed to summary.
pub fn run(selected: &[SelectedService]) -> Result<bool> {
    // Show what's been picked so far
    let list = selected
        .iter()
        .map(|s| format!("  • {}", s.image_ref))
        .collect::<Vec<_>>()
        .join("\n");

    cliclack::note("Services so far", list)?;

    match confirm("Add another service?").initial_value(false).interact() {
        Ok(answer) => Ok(answer),
        Err(_) => Ok(false), // treat cancellation as "no, continue"
    }
}
