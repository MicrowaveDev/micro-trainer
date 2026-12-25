#![cfg(feature = "whisper")]
//! Explicit opt-in checks for the two synthetic voices in bilingual.json.
use mt_transcription::Speech;
use std::{env, path::PathBuf};

#[test]
#[ignore = "requires trusted local English and multilingual models"]
fn english_only_weights_fail_closed() {
    let model = env::var("MT_WHISPER").unwrap();
    let silero = env::var("MT_SILERO").unwrap();
    for lang in ["ru", "auto"] {
        let error = Speech::load_language(&model, &silero, lang).err().unwrap();
        assert!(error.contains("multilingual"));
    }
}

#[test]
#[ignore = "requires synthetic bilingual WAVs and multilingual model"]
fn english_russian_and_auto() {
    let model = env::var("MT_MULTILINGUAL").unwrap();
    let silero = env::var("MT_SILERO").unwrap();
    let dir = PathBuf::from(env::var("MT_BILINGUAL").unwrap());
    // Each six-second slot contains one question followed by trailing silence.
    // Reuse a single decoder for Auto to exercise language changes.
    for lang in ["auto", "ru", "en"] {
        let mut speech = Speech::load_language(&model, &silero, lang).unwrap();
        for (start, channel, expected) in [
            (0, "Call", "ru"),
            (6000, "Call", "en"),
            (12000, "Mic", "ru"),
        ] {
            if lang != "auto" && lang != expected {
                continue;
            }
            let pcm = hound::WavReader::open(dir.join(format!("{channel}.wav")))
                .unwrap()
                .into_samples::<i16>()
                .skip(start * 16)
                .take(6000 * 16)
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            let turns = speech.push(channel, start as u64, &pcm).unwrap();
            assert_eq!(turns.len(), 1);
            let text = &turns[0].text;
            assert_eq!(
                text.chars().any(|c| ('А'..='я').contains(&c)),
                expected == "ru",
                "{lang} at {start}"
            );
            assert_eq!(turns[0].query, channel == "Call", "{lang} at {start}");
        }
        assert!(speech.finish().unwrap().is_empty());
    }
}
