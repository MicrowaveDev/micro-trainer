#![cfg(feature = "whisper")]
//! Run explicitly against the generated test directory, never a user's device.
use mt_transcription::Speech;
use std::path::PathBuf;

#[test]
#[ignore = "requires local models and experiments/speech/synthesize.py output"]
fn simultaneous_echo_gap_and_stop() {
    let dir = PathBuf::from(std::env::var("MT_SYNTHETIC").expect("synthetic replay directory"));
    let mut model = Speech::load(
        &std::env::var("MT_WHISPER").expect("local model"),
        &std::env::var("MT_SILERO").expect("local VAD"),
    )
    .unwrap();
    // First synthetic English question. Retain the speech but cut the
    // trailing silence to exercise the flush path independently of VAD.
    let samples = hound::WavReader::open(dir.join("Call.wav"))
        .unwrap()
        .into_samples::<i16>()
        .take(16000)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(samples.len(), 16000);
    let echo: Vec<_> = samples.iter().map(|s| s / 2).collect();
    assert!(model.push("Call", 0, &samples).unwrap().is_empty());
    assert!(model.push("Mic", 120, &echo).unwrap().is_empty());
    assert!(model.push("Mic", 0, &echo).is_err());
    // Simulate 600 ms of lost Call packets. An old fragment must be
    // flushed before a repeated question and get a different ID.
    let first = model.push("Call", 1600, &samples).unwrap();
    assert_eq!(first.len(), 1);
    assert!(first[0].query);
    let last = model.finish().unwrap();
    assert_eq!(last.len(), 2);
    assert_eq!(last[0].channel, "Mic");
    assert!(!last[0].query);
    assert_eq!(last[1].channel, "Call");
    assert!(last[1].query);
    assert_ne!(last[1].turn_id, first[0].turn_id);
    assert!(model.finish().unwrap().is_empty());
}
