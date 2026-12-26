//! Windows registry read helpers for Lightshot Screenshot Pro.

pub const APP_KEY: &str = "Software\\Lightshot\\Lightshot Screenshot Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lightshot Screenshot Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lightshot Screenshot Pro") },
        RegValue { name: "Version",     value: String::from("v2.7.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lightshot Screenshot Pro") },
        RegValue { name: "Publisher",       value: String::from("Lightshot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lightshot Screenshot Pro\\uninstall.exe\"") },
    ]
}
