//! MIDI controller input (Raw-o-mat addition).
//!
//! Opens every MIDI input port whose name contains "X-TOUCH" and forwards the
//! raw channel messages to the frontend as `midi-message` events. The mapping
//! from messages to editor actions lives in the frontend (`src/utils/midiMap.ts`).

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

const PORT_NAME_FILTER: &str = "X-TOUCH";
const RESCAN_INTERVAL: Duration = Duration::from_secs(3);

/// Output connections to the same devices, used for LED feedback.
static OUTPUTS: Mutex<Vec<(String, MidiOutputConnection)>> = Mutex::new(Vec::new());
static FIRST_MESSAGE_LOGGED: AtomicBool = AtomicBool::new(false);

/// Sends raw MIDI bytes (for example Note On for a button LED) to every connected controller.
#[tauri::command]
pub fn midi_send(bytes: Vec<u8>) -> Result<(), String> {
    let mut outputs = OUTPUTS.lock().map_err(|e| e.to_string())?;
    for (name, out) in outputs.iter_mut() {
        if let Err(err) = out.send(&bytes) {
            log::warn!("MIDI: could not send to '{name}': {err}");
        }
    }
    Ok(())
}

fn sync_outputs() {
    let Ok(scanner) = MidiOutput::new("Raw-o-mat out scan") else {
        return;
    };
    let present: Vec<(String, midir::MidiOutputPort)> = scanner
        .ports()
        .into_iter()
        .filter_map(|port| scanner.port_name(&port).ok().map(|name| (name, port)))
        .filter(|(name, _)| name.to_uppercase().contains(PORT_NAME_FILTER))
        .collect();
    let Ok(mut outputs) = OUTPUTS.lock() else {
        return;
    };
    outputs.retain(|(name, _)| present.iter().any(|(n, _)| n == name));
    for (name, port) in present {
        if outputs.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let Ok(out) = MidiOutput::new("Raw-o-mat") else {
            continue;
        };
        match out.connect(&port, "raw-o-mat-out") {
            Ok(conn) => {
                log::info!("MIDI: output connected to '{name}'");
                outputs.push((name, conn));
            }
            Err(err) => log::warn!("MIDI: could not open output '{name}': {err}"),
        }
    }
}

#[derive(Clone, Serialize)]
struct MidiMessage {
    status: u8,
    data1: u8,
    data2: u8,
}

#[derive(Clone, Serialize)]
struct MidiDevices {
    names: Vec<String>,
}

/// Starts a background thread that keeps matching MIDI inputs connected,
/// including devices plugged in after launch.
pub fn start(app: &AppHandle) {
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("midi-input".into())
        .spawn(move || run(app));
    if let Err(err) = spawned {
        log::warn!("MIDI: could not start input thread: {err}");
    }
}

fn run(app: AppHandle) {
    let mut connections: HashMap<String, MidiInputConnection<()>> = HashMap::new();
    // give the logger time to start, so connection messages end up in the log
    std::thread::sleep(Duration::from_secs(2));
    loop {
        sync_outputs();
        match MidiInput::new("Raw-o-mat scan") {
            Ok(scanner) => {
                let present: Vec<(String, midir::MidiInputPort)> = scanner
                    .ports()
                    .into_iter()
                    .filter_map(|port| scanner.port_name(&port).ok().map(|name| (name, port)))
                    .filter(|(name, _)| name.to_uppercase().contains(PORT_NAME_FILTER))
                    .collect();

                let before = connections.len();
                connections.retain(|name, _| present.iter().any(|(n, _)| n == name));
                let mut changed = connections.len() != before;

                for (name, port) in present {
                    if connections.contains_key(&name) {
                        continue;
                    }
                    if let Some(connection) = connect(&app, &name, &port) {
                        connections.insert(name, connection);
                        changed = true;
                    }
                }

                if changed {
                    let mut names: Vec<String> = connections.keys().cloned().collect();
                    names.sort();
                    let _ = app.emit("midi-devices", MidiDevices { names });
                }
            }
            Err(err) => log::warn!("MIDI: scan failed: {err}"),
        }
        std::thread::sleep(RESCAN_INTERVAL);
    }
}

fn connect(
    app: &AppHandle,
    name: &str,
    port: &midir::MidiInputPort,
) -> Option<MidiInputConnection<()>> {
    let mut input = MidiInput::new("Raw-o-mat").ok()?;
    input.ignore(Ignore::All);
    let app = app.clone();
    let result = input.connect(
        port,
        "raw-o-mat-in",
        move |_timestamp, bytes, _| {
            if !FIRST_MESSAGE_LOGGED.swap(true, Ordering::Relaxed) {
                log::info!("MIDI: first message received: {bytes:02X?}");
            }
            if bytes.len() >= 3 {
                let _ = app.emit(
                    "midi-message",
                    MidiMessage {
                        status: bytes[0],
                        data1: bytes[1],
                        data2: bytes[2],
                    },
                );
            }
        },
        (),
    );
    match result {
        Ok(connection) => {
            log::info!("MIDI: connected to '{name}'");
            Some(connection)
        }
        Err(err) => {
            log::warn!("MIDI: could not open '{name}': {err}");
            None
        }
    }
}
