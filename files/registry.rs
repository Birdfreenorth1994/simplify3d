//! Windows registry read helpers for Simplify3D.

pub const APP_KEY: &str = "Software\\Simplify3D\\Simplify3D";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Simplify3D";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Simplify3D") },
        RegValue { name: "Version",     value: String::from("v4.7.26") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Simplify3D") },
        RegValue { name: "Publisher",       value: String::from("Simplify3D") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Simplify3D\\uninstall.exe\"") },
    ]
}
