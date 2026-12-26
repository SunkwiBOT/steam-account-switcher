use std::fmt;
use std::io;

use steam_kit::error::StorageError;

use crate::error_code::ErrorCode;

#[derive(Debug)]
pub enum SteamError {
    Vdf { step: &'static str, offset: usize },
    Storage(StorageError),
    // ! Where Steam keeps the account it signs in, whatever the platform.
    Registry(StorageError),
    Config(ErrorCode),
}

impl SteamError {
    pub fn io(step: &'static str, source: io::Error) -> Self {
        SteamError::Storage(StorageError::io(step, source))
    }

    pub fn config(message: ErrorCode) -> Self {
        SteamError::Config(message)
    }

    pub fn code(&self) -> ErrorCode {
        match self {
            SteamError::Vdf { .. } => ErrorCode::InvalidSteamFile,
            SteamError::Storage(error) => error.code().into(),
            SteamError::Registry(_) => ErrorCode::SteamRegistryFailed,
            SteamError::Config(code) => *code,
        }
    }

    // ! Safe to log: never a path or a raw message.
    pub fn detail(&self) -> Option<String> {
        match self {
            SteamError::Vdf { step, offset } => Some(format!("step={step} offset={offset}")),
            SteamError::Storage(error) | SteamError::Registry(error) => Some(error.detail()),
            SteamError::Config(_) => None,
        }
    }
}

impl From<StorageError> for SteamError {
    fn from(error: StorageError) -> Self {
        SteamError::Storage(error)
    }
}

impl fmt::Display for SteamError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code().as_str())
    }
}

impl std::error::Error for SteamError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SteamError::Storage(error) | SteamError::Registry(error) => error.source(),
            SteamError::Vdf { .. } | SteamError::Config(_) => None,
        }
    }
}

pub type Result<T> = std::result::Result<T, SteamError>;
