use crate::error::{Result, SteamError};
use crate::model::SteamInstallation;

pub(crate) const WRITE_STEP: &str = "write_auto_login";

pub fn read_auto_login(installation: &SteamInstallation) -> Result<String> {
    #[cfg(windows)]
    {
        let _ = installation;
        Ok(crate::windows_registry::read_auto_login().unwrap_or_default())
    }

    #[cfg(not(windows))]
    crate::vdf_registry::read_auto_login(installation)
}

// ! An empty name clears the selection.
pub fn write_auto_login(installation: &SteamInstallation, account_name: &str) -> Result<()> {
    #[cfg(windows)]
    let written = {
        let _ = installation;
        crate::windows_registry::write_auto_login(account_name)
            .map_err(|error| SteamError::io(WRITE_STEP, error))
    };

    #[cfg(not(windows))]
    let written = crate::vdf_registry::write_auto_login(installation, account_name);

    written.map_err(|error| match error {
        SteamError::Storage(error) => SteamError::Registry(error),
        other => other,
    })
}
