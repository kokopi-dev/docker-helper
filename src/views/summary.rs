use anyhow::Result;

use crate::state::SelectedService;

/// Displays the final list of selected services and signals completion.
///
/// This is the last view in the pipeline. It hands off to the
/// docker-compose generator step (not yet implemented).
pub fn run(selected: &[SelectedService]) -> Result<()> {
    let list = selected
        .iter()
        .map(|s| s.image_ref.as_str())
        .collect::<Vec<_>>()
        .join(", ");

    cliclack::outro(format!("Selected services: {}", list))?;

    // TODO: pass `selected` into the docker-compose generator

    Ok(())
}
