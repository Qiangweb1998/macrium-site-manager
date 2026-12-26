//! Windows registry read helpers for Macrium Site Manager.

pub const APP_KEY: &str = "Software\\Macrium\\Macrium Site Manager";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Macrium Site Manager";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Macrium Site Manager") },
        RegValue { name: "Version",     value: String::from("v3.2.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Macrium Site Manager") },
        RegValue { name: "Publisher",       value: String::from("Macrium") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Macrium Site Manager\\uninstall.exe\"") },
    ]
}
