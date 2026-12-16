//! In-game Quality of Life EEex Options module (`override/M_CBMQOL.lua`) management.
//! Players with completed BG or IWD installations can add, update, or remove this runtime-only
//! module from Updates without reinstalling or triggering WeiDU.

use bg_engine::ingame_qol::{IngameQolState, IngameQolStatus};
use serde::Serialize;

use super::{CommandError, NativeBridge};

fn qol_error(action: &str, error: impl std::fmt::Display) -> CommandError {
    CommandError::new(
        "ingame_qol_failed",
        format!("In-game Quality of Life could not be {action}."),
        "Close the game and wait for any update of this installation to finish, then try again.",
        error.to_string(),
    )
}

/// Paths in engine messages without the `\\?\` prefix of canonical Windows paths.
fn display_detail(detail: Option<String>) -> Option<String> {
    detail.map(|detail| detail.replace(r"\\?\UNC\", r"\\").replace(r"\\?\", ""))
}

/// Status of the bundled in-game Quality of Life module for one managed installation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngameQolStatusResponse {
    pub install_id: String,
    pub state: IngameQolState,
    pub available_version: String,
    pub installed: bool,
    pub detail: Option<String>,
}

impl IngameQolStatusResponse {
    fn new(install_id: &str, status: IngameQolStatus) -> Self {
        Self {
            install_id: install_id.to_owned(),
            state: status.state,
            available_version: status.available_version,
            installed: status.installed,
            detail: display_detail(status.detail),
        }
    }
}

impl NativeBridge {
    /// Read-only inspection of `override/M_CBMQOL.lua` for one available installation.
    pub fn ingame_qol_status(
        &self,
        install_id: &str,
    ) -> Result<IngameQolStatusResponse, CommandError> {
        let record = self.available_managed_install(install_id)?.record;
        Ok(IngameQolStatusResponse::new(
            install_id,
            bg_engine::ingame_qol::status(&record.managed_root),
        ))
    }

    /// Adds or updates `override/M_CBMQOL.lua` for one available installation.
    pub fn install_ingame_qol(
        &self,
        install_id: &str,
    ) -> Result<IngameQolStatusResponse, CommandError> {
        let _guard = self.begin_app_update()?;
        let record = self.available_managed_install(install_id)?.record;
        let locks = self
            .target_locks
            .as_ref()
            .ok_or_else(|| qol_error("installed", "Application data is unavailable."))?;
        let status = bg_engine::ingame_qol::install_locked(locks, &record.managed_root)
            .map_err(|error| qol_error("installed", error))?;
        Ok(IngameQolStatusResponse::new(install_id, status))
    }

    /// Removes `override/M_CBMQOL.lua` cleanly from one available installation.
    pub fn remove_ingame_qol(
        &self,
        install_id: &str,
    ) -> Result<IngameQolStatusResponse, CommandError> {
        let _guard = self.begin_app_update()?;
        let record = self.available_managed_install(install_id)?.record;
        let locks = self
            .target_locks
            .as_ref()
            .ok_or_else(|| qol_error("removed", "Application data is unavailable."))?;
        let status = bg_engine::ingame_qol::remove_locked(locks, &record.managed_root)
            .map_err(|error| qol_error("removed", error))?;
        Ok(IngameQolStatusResponse::new(install_id, status))
    }
}
