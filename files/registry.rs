//! Windows registry read helpers for Autocad Lt 2026.

pub const APP_KEY: &str = "Software\\Autocad\\Autocad Lt 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Autocad Lt 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Autocad Lt 2026") },
        RegValue { name: "Version",     value: String::from("v3.7.20") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Autocad Lt 2026") },
        RegValue { name: "Publisher",       value: String::from("Autocad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Autocad Lt 2026\\uninstall.exe\"") },
    ]
}
