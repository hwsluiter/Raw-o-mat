//! MIDI controller input (Raw-o-mat addition).
//!
//! Opens every MIDI input port whose name contains "X-TOUCH" and forwards the
//! raw channel messages to the frontend as `midi-message` events. The mapping
//! from messages to editor actions lives in the frontend (`src/utils/midiMap.ts`).

use std::collections::HashMap;
use std::time::Duration;

use midir::{Ignore, MidiInput, MidiInputConnection};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

const PORT_NAME_FILTER: &str = "X-TOUCH";
const RESCAN_INTERVAL: Duration = Duration::from_secs(3);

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
    loop {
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
            Err(err) => log::debug!("MIDI: scan failed: {err}"),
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
