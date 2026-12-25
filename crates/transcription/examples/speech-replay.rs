//! Prints synthetic benchmark transcripts. Never use private recordings here.
use mt_transcription::{Speech, Turn};
use serde_json::json;
use std::{path::Path, time::Instant};

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !(4..=5).contains(&args.len()) || !matches!(args[3].as_str(), "call" | "both") {
        return Err(
            "Usage: speech-replay MODEL SILERO REPLAY_DIRECTORY call|both [en|ru|auto]".into(),
        );
    }
    let start = Instant::now();
    let language = args.get(4).map(String::as_str).unwrap_or("en");
    let mut speech = Speech::load_language(&args[0], &args[1], language)?;
    eprintln!(
        "whisper.cpp {} load={:.1}ms",
        whisper_rs::WHISPER_CPP_VERSION,
        start.elapsed().as_secs_f64() * 1000.
    );
    let tracks = ["Call", "Mic"].map(|channel| {
        let reader =
            hound::WavReader::open(Path::new(&args[2]).join(format!("{channel}.wav"))).unwrap();
        assert_eq!(reader.spec().sample_rate, 16000);
        assert_eq!(reader.spec().channels, 1);
        reader
            .into_samples::<i16>()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    });
    let count = if args[3] == "call" { 1 } else { 2 };
    let samples = tracks[0].len();
    assert_eq!(samples, tracks[1].len());
    let session = format!(
        "speech-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let mut sequence = 0_u64;
    let mut report = |turns: Vec<Turn>, available: usize, compute_ms: f64| {
        for t in turns {
            sequence += 1;
            let event = json!({
                "sessionId":session, "sequence":sequence, "elapsedMs":available,
                "turnId":t.turn_id, "revision":t.revision, "channel":t.channel,
                "startMs":t.start_ms, "endMs":t.end_ms, "text":t.text, "query":t.query,
                "availableMs":available, "computeMs":compute_ms
            });
            println!("{event}");
        }
    };
    let run = Instant::now();
    // Model one serial Call-first worker with 32 ms audio packets. Replay
    // faster than real time while carrying simulated backlog across packets.
    let mut backlog = 0.0_f64;
    for offset in (0..samples).step_by(512) {
        let end = (offset + 512).min(samples);
        backlog = (backlog - (end - offset) as f64 / 16.).max(0.);
        for (track, channel) in tracks.iter().zip(["Call", "Mic"]).take(count) {
            let begin = Instant::now();
            let turns = speech.push(channel, (offset / 16) as u64, &track[offset..end])?;
            let elapsed = begin.elapsed().as_secs_f64() * 1000.;
            backlog += elapsed;
            report(turns, end / 16 + backlog.ceil() as usize, elapsed);
        }
    }
    let begin = Instant::now();
    let turns = speech.finish()?;
    let elapsed = begin.elapsed().as_secs_f64() * 1000.;
    report(
        turns,
        samples / 16 + (backlog + elapsed).ceil() as usize,
        elapsed,
    );
    eprintln!(
        "replayed {:.2}s in {:.2}s",
        samples as f64 / 16000.,
        run.elapsed().as_secs_f64()
    );
    Ok(())
}
