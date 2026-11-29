//! Windows registry read helpers for Adobe Bridge 2026.

pub const APP_KEY: &str = "Software\\Adobe\\Adobe Bridge 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Adobe Bridge 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Adobe Bridge 2026") },
        RegValue { name: "Version",     value: String::from("v3.5.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Adobe Bridge 2026") },
        RegValue { name: "Publisher",       value: String::from("Adobe") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Adobe Bridge 2026\\uninstall.exe\"") },
    ]
}
