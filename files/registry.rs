//! Windows registry read helpers for Renamer Pro Desktop Mac.

pub const APP_KEY: &str = "Software\\Renamer\\Renamer Pro Desktop Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Renamer Pro Desktop Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Renamer Pro Desktop Mac") },
        RegValue { name: "Version",     value: String::from("v4.4.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Renamer Pro Desktop Mac") },
        RegValue { name: "Publisher",       value: String::from("Renamer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Renamer Pro Desktop Mac\\uninstall.exe\"") },
    ]
}
