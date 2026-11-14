//! Windows registry read helpers for Speccy Pro 2026.

pub const APP_KEY: &str = "Software\\Speccy\\Speccy Pro 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Speccy Pro 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Speccy Pro 2026") },
        RegValue { name: "Version",     value: String::from("v3.4.18") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Speccy Pro 2026") },
        RegValue { name: "Publisher",       value: String::from("Speccy") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Speccy Pro 2026\\uninstall.exe\"") },
    ]
}
