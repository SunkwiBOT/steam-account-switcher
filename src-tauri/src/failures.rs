use steam_core::error::SteamError;
use steam_core::error_code::ErrorCode;
use steam_kit::logging;

pub fn log(action: &'static str, error: &SteamError) -> ErrorCode {
    logging::write(&failure_line(action, error));
    error.code()
}

fn failure_line(action: &'static str, error: &SteamError) -> String {
    let mut line = format!("action={action} status=failed code={}", error.code());
    if let Some(detail) = error.detail() {
        line.push_str(&format!(" detail={detail}"));
    }
    line
}

#[derive(Default)]
pub struct FailureLog(Option<String>);

impl FailureLog {
    pub fn record<T>(&mut self, action: &'static str, result: &Result<T, SteamError>) {
        let line = result
            .as_ref()
            .err()
            .map(|error| failure_line(action, error));
        if line == self.0 {
            return;
        }

        if let Some(line) = &line {
            logging::write(line);
        }
        self.0 = line;
    }
}
