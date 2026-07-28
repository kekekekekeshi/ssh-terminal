#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    ssh_connection_manager_lib::run()
}
