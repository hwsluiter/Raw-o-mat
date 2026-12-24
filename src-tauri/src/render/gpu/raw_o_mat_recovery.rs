//! Raw-o-mat: way back to the real GPU after a device loss.
//!
//! When the graphics driver resets, the GPU is missing for a moment. The context is rebuilt right
//! away and then only finds the software adapter of the system (on Windows the "Microsoft Basic
//! Render Driver"). Without this module the app stays on it until it is restarted, and every
//! render and export takes many times longer.
//!
//! Once a real GPU has been in use and a rebuilt context lands on a software adapter, this module
//! looks for a real adapter again, a few times with growing pauses. When one is there, the context
//! is rebuilt through the existing device-lost path.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const FIRST_WAIT: Duration = Duration::from_secs(5);
const MAX_PROBES: u32 = 6;

struct Probe {
    next: Instant,
    wait: Duration,
    done: u32,
}

impl Probe {
    fn new(now: Instant) -> Self {
        Self {
            next: now + FIRST_WAIT,
            wait: FIRST_WAIT,
            done: 0,
        }
    }

    /// True when it is time to look for a real adapter. Each look doubles the pause before the
    /// next one, and after `MAX_PROBES` looks the search ends.
    fn due(&mut self, now: Instant) -> bool {
        if self.done >= MAX_PROBES || now < self.next {
            return false;
        }
        self.done += 1;
        self.wait *= 2;
        self.next = now + self.wait;
        true
    }
}

static REAL_GPU_SEEN: AtomicBool = AtomicBool::new(false);
static ON_SOFTWARE_AFTER_LOSS: AtomicBool = AtomicBool::new(false);
static PROBE: Mutex<Option<Probe>> = Mutex::new(None);

fn is_software(device_type: wgpu::DeviceType) -> bool {
    device_type == wgpu::DeviceType::Cpu
}

fn has_real_adapter(device_types: impl IntoIterator<Item = wgpu::DeviceType>) -> bool {
    device_types
        .into_iter()
        .any(|device_type| !is_software(device_type))
}

/// Called with every adapter a new GPU context is built on.
pub fn adapter_chosen(adapter: &wgpu::AdapterInfo) {
    let mut probe = PROBE.lock().unwrap_or_else(|e| e.into_inner());
    if !is_software(adapter.device_type) {
        REAL_GPU_SEEN.store(true, Ordering::Release);
        if ON_SOFTWARE_AFTER_LOSS.swap(false, Ordering::AcqRel) {
            log::info!(
                "Back on the real GPU after the device loss: {}",
                adapter.name
            );
        }
        *probe = None;
        return;
    }
    if !REAL_GPU_SEEN.load(Ordering::Acquire) {
        return;
    }
    ON_SOFTWARE_AFTER_LOSS.store(true, Ordering::Release);
    log::warn!(
        "The GPU is gone and only the software adapter '{}' is left. Rendering and exporting are \
         much slower until the GPU is back; looking for it again shortly.",
        adapter.name
    );
    if probe.is_none() {
        *probe = Some(Probe::new(Instant::now()));
    }
}

/// True when the app runs on a software adapter after a device loss and a real adapter can be
/// found again. The caller then rebuilds the GPU context.
pub fn real_gpu_is_back() -> bool {
    if !ON_SOFTWARE_AFTER_LOSS.load(Ordering::Acquire) {
        return false;
    }
    {
        let mut probe = PROBE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(probe) = probe.as_mut() else {
            return false;
        };
        if !probe.due(Instant::now()) {
            return false;
        }
        if probe.done == MAX_PROBES {
            log::warn!(
                "Last look for the real GPU. If it is still missing, restart the app to get it back."
            );
        }
    }

    #[allow(unused_mut)]
    let mut instance_desc = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    #[cfg(target_os = "windows")]
    if std::env::var("WGPU_BACKEND").is_err() {
        instance_desc.backends = wgpu::Backends::PRIMARY;
    }
    let backends = instance_desc.backends;
    let instance = wgpu::Instance::new(instance_desc);
    let adapters = pollster::block_on(instance.enumerate_adapters(backends));
    let found = has_real_adapter(
        adapters
            .iter()
            .map(|adapter| adapter.get_info().device_type),
    );
    if found {
        log::info!("A real GPU adapter is available again.");
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn software_adapter_is_not_a_real_gpu() {
        assert!(!has_real_adapter([wgpu::DeviceType::Cpu]));
        assert!(!has_real_adapter([]));
        assert!(has_real_adapter([
            wgpu::DeviceType::Cpu,
            wgpu::DeviceType::IntegratedGpu
        ]));
        assert!(has_real_adapter([wgpu::DeviceType::DiscreteGpu]));
    }

    #[test]
    fn probe_waits_longer_each_time_and_ends() {
        let start = Instant::now();
        let mut probe = Probe::new(start);
        assert!(!probe.due(start));
        assert!(!probe.due(start + Duration::from_secs(4)));

        let mut now = start + Duration::from_secs(5);
        assert!(probe.due(now));
        assert!(!probe.due(now + Duration::from_secs(9)));
        now += Duration::from_secs(10);
        assert!(probe.due(now));
        assert!(!probe.due(now + Duration::from_secs(19)));

        let mut looks = 2;
        for _ in 0..20 {
            now += Duration::from_secs(3600);
            if probe.due(now) {
                looks += 1;
            }
        }
        assert_eq!(looks, MAX_PROBES);
    }
}
