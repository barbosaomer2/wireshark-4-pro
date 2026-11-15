//! Windows registry read helpers for Wireshark 4 Pro.

pub const APP_KEY: &str = "Software\\Wireshark\\Wireshark 4 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wireshark 4 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wireshark 4 Pro") },
        RegValue { name: "Version",     value: String::from("v3.9.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wireshark 4 Pro") },
        RegValue { name: "Publisher",       value: String::from("Wireshark") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wireshark 4 Pro\\uninstall.exe\"") },
    ]
}
