//! Windows registry read helpers for Tone2 Icarus 3.

pub const APP_KEY: &str = "Software\\Tone2\\Tone2 Icarus 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tone2 Icarus 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tone2 Icarus 3") },
        RegValue { name: "Version",     value: String::from("v1.0.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tone2 Icarus 3") },
        RegValue { name: "Publisher",       value: String::from("Tone2") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tone2 Icarus 3\\uninstall.exe\"") },
    ]
}
