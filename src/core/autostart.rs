//! Windows per-user autostart entry.
//!
//! The GUI registers itself under
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` so Windows starts it
//! when the current user signs in. No administrator rights are required.

use anyhow::{Context, Result};
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};
use winreg::RegKey;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "Zapret2Gui";

fn quoted_exe_path() -> Result<String> {
    let exe = std::env::current_exe().context("не удалось определить путь к программе")?;
    Ok(format!("\"{}\"", exe.display()))
}

/// True when the `Run` entry exists and points at the current executable.
pub fn is_enabled() -> bool {
    let Ok(expected) = quoted_exe_path() else {
        return false;
    };
    let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN_KEY, KEY_READ)
    else {
        return false;
    };
    key.get_value::<String, _>(VALUE_NAME)
        .map(|value| value.trim().eq_ignore_ascii_case(expected.trim()))
        .unwrap_or(false)
}

/// Adds or removes the per-user autostart entry.
pub fn set_enabled(enabled: bool) -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if enabled {
        let (key, _) = hkcu
            .create_subkey(RUN_KEY)
            .with_context(|| format!("не удалось открыть HKCU\\{RUN_KEY}"))?;
        let value = quoted_exe_path()?;
        key.set_value(VALUE_NAME, &value)
            .with_context(|| format!("не удалось записать значение {VALUE_NAME}"))?;
        return Ok(());
    }

    let key = match hkcu.open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE) {
        Ok(key) => key,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err).with_context(|| format!("не удалось открыть HKCU\\{RUN_KEY}")),
    };
    match key.delete_value(VALUE_NAME) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err).with_context(|| format!("не удалось удалить значение {VALUE_NAME}")),
    }
}
