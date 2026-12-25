# mt-audio

Call is **all system output**. There is no app isolation. Mic uses CPAL. Start on a background worker only after consent. Supply a concrete microphone name from `microphones()` or None for the current default. Device name collisions fail. The callback receives sequential mono signed 16-bit samples at 16 kHz for each channel. Its clock starts when both backends have started. Keep the callback nonblocking, put archival work ahead of recognition and keep receiving through Drop. Mark any frame with `gap` as partial. Frames use callback arrival time minus packet duration, with fractional sample accumulation, one-sample drift corrections and silence on large jumps. A queue is bounded to 500 ms or 64 packets, whichever comes first. A loss flag marks overrun or device errors even if their duration cannot be determined.

## Offline verification

Run in this directory.

```sh
cargo test
cargo test --config 'profile.test.package.mt-audio.opt-level=3' hour -- --ignored --nocapture
cargo build --example check_audio
```

The accelerated hour test feeds the resampler 10 ms packets, with simulated clock errors of +120 ppm at 44.1 kHz and −120 ppm at 48 kHz. On macOS arm64 the output differed from the respective simulated clocks by −21 ms and +20 ms. The prototype uses an area-average resampler. Voice quality, device latency, route changes, long suspends and live clock skew need independent validation.

## Optional manual meter

Only in a private environment with permission for both sources, no meeting or bystanders, run `cargo run --example check_audio -- --allow-system-and-mic`. Append a quoted microphone name to select it. This reads both sources for five seconds and prints peak levels and missing sample counts. It writes no files. Use an isolated synthetic test tone over headphones and a separate tone source near the microphone. Check each source in isolation, then together. Silent levels may reflect missing permissions. Stop if unexpected sources appear.

- macOS 14.2+ uses a private mono Core Audio process tap. Grant microphone and system audio recording access to the actual launcher. A packaged app needs NSMicrophoneUsageDescription and NSAudioCaptureUsageDescription. Denied microphone access must fail startup.
- Windows uses the current default render endpoint via CPAL WASAPI loopback.
- Linux needs ALSA development headers and [pw-record with raw PCM support](https://docs.pipewire.org/page_man_pw-cat_1.html). Set MT_PIPEWIRE_SINK_SERIAL to the numeric object.serial of the intended output sink from `wpctl inspect @DEFAULT_AUDIO_SINK@`. Recheck it after a restart. No default target is substituted by this adapter.

For platform acceptance, also run the app with approved synthetic sources, test denying the second stream, disconnecting each device, Bluetooth route changes, sleep and wake, and compare simultaneous pulses at the beginning and end of an hour in the saved files. Check the surviving channel and Partial status on gaps. No live hardware results are claimed here.
