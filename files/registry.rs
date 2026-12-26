//! Windows registry read helpers for Pgadmin 4 Portable 8.

pub const APP_KEY: &str = "Software\\Pgadmin\\Pgadmin 4 Portable 8";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pgadmin 4 Portable 8";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pgadmin 4 Portable 8") },
        RegValue { name: "Version",     value: String::from("v1.6.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pgadmin 4 Portable 8") },
        RegValue { name: "Publisher",       value: String::from("Pgadmin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pgadmin 4 Portable 8\\uninstall.exe\"") },
    ]
}
