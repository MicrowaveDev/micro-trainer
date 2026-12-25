//! Manual opt-in meter. Never starts capture when run without explicit consent.
use mt_audio::{Capture, Channel};
use std::time::Duration;

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some("--allow-system-and-mic") {
        return Err("Manual test only. In a private, approved environment pass --allow-system-and-mic to meter five seconds of all system output and microphone input.".into());
    }
    let mut levels = [0u16; 2];
    let mut gaps = [0usize; 2];
    let mut next = 500;
    let capture = Capture::start(args.next(), move |frame| {
        let index = usize::from(frame.channel == Channel::Mic);
        if frame.gap {
            gaps[index] += frame.samples.len()
        }
        for s in frame.samples {
            levels[index] = levels[index].max(s.unsigned_abs())
        }
        if frame.at_ms >= next {
            println!(
                "{}ms peaks Call {}, Mic {}, missing samples {:?}",
                frame.at_ms, levels[0], levels[1], gaps
            );
            levels = [0; 2];
            next += 500;
        }
    })?;
    std::thread::sleep(Duration::from_secs(5));
    drop(capture);
    Ok(())
}
