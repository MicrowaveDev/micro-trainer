use super::*;

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use std::ffi::c_void;
    extern "C" {
        fn mt_start(ctx: *const c_void, handle: *mut *mut c_void) -> i32;
        fn mt_stop(handle: *mut c_void);
        fn mt_authorize_mic() -> bool;
    }
    pub(crate) fn authorize_mic() -> Result<(), String> {
        if unsafe { mt_authorize_mic() } {
            Ok(())
        } else {
            Err("Allow Micro Trainer microphone access in System Settings, then retry.".into())
        }
    }
    // The Arc holds the context until the native IOProc has stopped.
    pub(crate) struct Tap {
        handle: *mut c_void,
        _context: Arc<Input>,
    }
    impl Drop for Tap {
        fn drop(&mut self) {
            unsafe { mt_stop(self.handle) }
        }
    }
    #[no_mangle]
    unsafe extern "C" fn mt_receive(ctx: *const Input, data: *const f32, count: u32, rate: u32) {
        let input = &*ctx;
        if data.is_null() || count == 0 || rate == 0 {
            input.loss.store(true, Ordering::Release);
            return;
        }
        input.enqueue(std::slice::from_raw_parts(data, count as usize), 1, rate);
    }
    pub(crate) fn start(input: Arc<Input>) -> Result<Tap, String> {
        let mut handle = std::ptr::null_mut();
        let code = unsafe { mt_start(Arc::as_ptr(&input).cast(), &mut handle) };
        match code {
            0 => Ok(Tap {
                handle,
                _context: input,
            }),
            -3 => Err("System sound requires macOS 14.2+".into()),
            -2 => Err("Unsupported Core Audio tap format".into()),
            _ => Err(format!(
                "Core Audio tap failed ({code}). Check System Audio Recording access."
            )),
        }
    }
}
#[cfg(target_os = "macos")]
pub(crate) use mac::{authorize_mic, start};

#[cfg(target_os = "windows")]
pub(crate) fn start(input: Arc<Input>) -> Result<cpal::Stream, String> {
    // CPAL enables WASAPI loopback on a render endpoint opened as input.
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("Missing WASAPI output")?;
    let config = device.default_output_config().map_err(describe)?;
    open(&device, config, input)
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::{
        io::Read,
        process::{Child, Command, Stdio},
    };
    pub(crate) struct Monitor(Child, Option<thread::JoinHandle<()>>, Arc<AtomicBool>);
    impl Drop for Monitor {
        fn drop(&mut self) {
            self.2.store(true, Ordering::Release);
            let _ = self.0.kill();
            let _ = self.0.wait();
            if let Some(worker) = self.1.take() {
                let _ = worker.join();
            }
        }
    }
    pub(crate) fn start(input: Arc<Input>) -> Result<Monitor, String> {
        // Pin a concrete sink serial, never fall back to a microphone.
        let serial = std::env::var("MT_PIPEWIRE_SINK_SERIAL")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .filter(|n| *n > 0)
            .ok_or("Choose MT_PIPEWIRE_SINK_SERIAL from wpctl inspect @DEFAULT_AUDIO_SINK@")?;
        let child=Command::new("pw-record")
            .env_remove("OPENAI_KEY")
            .env_remove("MT_LUNA_ENV_FILE")
            .args(["--raw","--rate=16000","--channels=1","--format=s16",
              "--properties={ stream.capture.sink = true node.dont-reconnect = true node.dont-fallback = true }",
              "--target",&serial.to_string(),"-"])
            .stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(describe)?;
        let closing = Arc::new(AtomicBool::new(false));
        let mut monitor = Monitor(child, None, closing.clone());
        let mut stdout = monitor
            .0
            .stdout
            .take()
            .ok_or("PipeWire stream unavailable")?;
        let (ready, rx) = mpsc::sync_channel(1);
        monitor.1 = Some(thread::spawn(move || {
            let mut buf = [0u8; 640];
            let mut samples = [0i16; 320];
            let mut first = true;
            while stdout.read_exact(&mut buf).is_ok() {
                if first {
                    let _ = ready.send(());
                    first = false
                }
                for (s, pair) in samples.iter_mut().zip(buf.chunks_exact(2)) {
                    *s = i16::from_le_bytes([pair[0], pair[1]]);
                }
                input.enqueue(&samples, 1, 16000);
            }
            monitor_end(&input, &closing);
        }));
        rx.recv_timeout(Duration::from_secs(3))
            .map_err(|_| "PipeWire monitor unavailable")?;
        Ok(monitor)
    }
}
#[cfg(target_os = "linux")]
pub(crate) use linux::start;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub(crate) fn start(_: Arc<Input>) -> Result<(), String> {
    Err("Unsupported platform".into())
}

#[cfg(any(test, target_os = "linux"))]
fn monitor_end(input: &Input, closing: &AtomicBool) {
    if !closing.load(Ordering::Acquire) {
        input.loss.store(true, Ordering::Release)
    }
}
#[test]
fn normal_monitor_shutdown_is_not_a_gap() {
    let input = Input::new(Arc::new(OnceLock::new()));
    monitor_end(&input, &AtomicBool::new(true));
    assert!(!input.loss.load(Ordering::Acquire));
    monitor_end(&input, &AtomicBool::new(false));
    assert!(input.loss.load(Ordering::Acquire));
}
