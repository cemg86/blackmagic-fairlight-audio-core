//! Windows registry read helpers for Blackmagic Fairlight Audio Core.

pub const APP_KEY: &str = "Software\\Blackmagic\\Blackmagic Fairlight Audio Core";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Blackmagic Fairlight Audio Core";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Blackmagic Fairlight Audio Core") },
        RegValue { name: "Version",     value: String::from("v1.6.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Blackmagic Fairlight Audio Core") },
        RegValue { name: "Publisher",       value: String::from("Blackmagic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Blackmagic Fairlight Audio Core\\uninstall.exe\"") },
    ]
}
