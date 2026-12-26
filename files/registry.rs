//! Windows registry read helpers for Stellar Data Recovery Technician 11.

pub const APP_KEY: &str = "Software\\Stellar\\Stellar Data Recovery Technician 11";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Stellar Data Recovery Technician 11";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Stellar Data Recovery Technician 11") },
        RegValue { name: "Version",     value: String::from("v1.6.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Stellar Data Recovery Technician 11") },
        RegValue { name: "Publisher",       value: String::from("Stellar") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Stellar Data Recovery Technician 11\\uninstall.exe\"") },
    ]
}
