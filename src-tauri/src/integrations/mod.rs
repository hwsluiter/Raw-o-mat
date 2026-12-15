pub mod edit_in;
pub mod immich;
#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
pub mod midi;
/// No MIDI on the mobile targets: the command exists so the handler list is the same everywhere.
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub mod midi {
    #[tauri::command]
    pub fn midi_send(_bytes: Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
pub mod tethering;
