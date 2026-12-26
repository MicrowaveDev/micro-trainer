use super::{check, private, Case, Result, Row};
use mt_transcription::Speech;
use serde_json::{json, Value};
use std::{fs::File, io::BufReader, time::Instant};

type Track = hound::WavReader<BufReader<File>>;
fn track(name: &str) -> Result<Track> {
    let reader =
        hound::WavReader::new(BufReader::new(private::open(name)?)).map_err(|_| "invalid WAV")?;
    check(
        reader.spec()
            == hound::WavSpec {
                channels: 1,
                sample_rate: 16000,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            }
            && reader.duration() > 0,
    )?;
    Ok(reader)
}

// Native libraries may bypass Rust logging. Keep both descriptors closed to the terminal.
fn silence_native() -> Result<()> {
    use std::os::fd::AsRawFd;
    let null = File::options()
        .write(true)
        .open("/dev/null")
        .map_err(|_| "cannot silence native output")?;
    for fd in [1, 2] {
        // SAFETY: null stays open during dup2 and the CLI is single-purpose.
        check(unsafe { libc::dup2(null.as_raw_fd(), fd) } >= 0)?;
    }
    Ok(())
}

pub fn replay(case: &Case, hashes: &mut Value, runtime: &mut Value) -> Result<Vec<Row>> {
    let call = case.call.as_deref().ok_or("missing call")?;
    let mic = case.mic.as_deref().ok_or("missing mic")?;
    let whisper = case.whisper.as_deref().ok_or("missing whisper")?;
    let silero = case.silero.as_deref().ok_or("missing silero")?;
    check(call != mic && whisper != silero)?;
    let mut tracks = [track(call)?, track(mic)?];
    let len = tracks[0].duration() as usize;
    check(len == tracks[1].duration() as usize)?;
    for (key, name) in [("call", call), ("mic", mic)] {
        hashes[key] = private::hash(private::open(name)?)?.into();
    }
    for (key, name) in [("whisper", whisper), ("silero", silero)] {
        hashes[key] = private::hash(private::model(name)?)?.into();
    }
    silence_native()?;
    let start = Instant::now();
    let mut speech =
        Speech::load_language(whisper, silero, &case.language).map_err(|_| "speech load failed")?;
    let load_ms = start.elapsed().as_millis() as u64;
    let mut turns = vec![];
    let begin = Instant::now();
    frames(&mut tracks, |channel, start, samples| {
        turns.extend(
            speech
                .push(channel, start, samples)
                .map_err(|_| "speech failed")?,
        );
        Ok(())
    })?;
    turns.extend(speech.finish().map_err(|_| "speech flush failed")?);
    *runtime = json!({"mode":"accelerated","samplesPerTrack":len,"frameMs":40,"loadMs":load_ms,"decodeMs":begin.elapsed().as_millis() as u64});
    Ok(turns
        .into_iter()
        .map(|t| Row {
            channel: t.channel,
            start: t.start_ms,
            end: Some(t.end_ms),
            text: t.text,
            id: t.turn_id,
            revision: t.revision,
        })
        .collect())
}

fn frames(
    tracks: &mut [Track; 2],
    mut push: impl FnMut(&str, u64, &[i16]) -> Result<()>,
) -> Result<()> {
    let len = tracks[0].duration() as usize;
    let mut frame = [0i16; 640];

    for offset in (0..len).step_by(640) {
        let size = (len - offset).min(640);
        for (reader, channel) in tracks.iter_mut().zip(["Call", "Mic"]) {
            let mut samples = reader.samples::<i16>();
            for sample in &mut frame[..size] {
                *sample = samples
                    .next()
                    .ok_or("short WAV")?
                    .map_err(|_| "invalid sample")?;
            }
            push(channel, (offset / 16) as u64, &frame[..size])?;
        }
    }
    Ok(())
}

#[test]
fn sends_call_first_with_partial_final_frame() {
    let mut tracks = [1, -1].map(|value| {
        let mut file = tempfile::tempfile().unwrap();
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 16000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::new(&mut file, spec).unwrap();
        for _ in 0..657 {
            writer.write_sample(value as i16).unwrap();
        }
        writer.finalize().unwrap();
        std::io::Seek::rewind(&mut file).unwrap();
        Track::new(BufReader::new(file)).unwrap()
    });
    let mut seen = vec![];
    frames(&mut tracks, |ch, start, samples| {
        seen.push((ch.to_string(), start, samples.len(), samples[0]));
        Ok(())
    })
    .unwrap();
    assert_eq!(
        seen,
        vec![
            ("Call".into(), 0, 640, 1),
            ("Mic".into(), 0, 640, -1),
            ("Call".into(), 40, 17, 1),
            ("Mic".into(), 40, 17, -1)
        ]
    );
}
