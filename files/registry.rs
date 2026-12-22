//! Windows registry read helpers for Refx Nexus 5.

pub const APP_KEY: &str = "Software\\Refx\\Refx Nexus 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Refx Nexus 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Refx Nexus 5") },
        RegValue { name: "Version",     value: String::from("v3.3.2") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Refx Nexus 5") },
        RegValue { name: "Publisher",       value: String::from("Refx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Refx Nexus 5\\uninstall.exe\"") },
    ]
}
