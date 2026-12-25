# 0A • Two-channel PCM feasibility

Run `/usr/bin/time -l python3 experiments/audio/probe.py --seconds 3600` on macOS, or omit the time wrapper elsewhere. Allow 231 MB free in the system temporary directory. The offline child writes one hour of generated samples faster than real time with a shared sample counter and fsync every two seconds. It deliberately exits without finalization, with one extra byte per track. The parent repairs the known PCM headers in this temporary fixture, checks duration, frequency via rising zero crossings and last-second readability. Production recovery belongs to the archive component.

Observed on macOS 15.7.7 arm64: 2.72 s wall, 0.15 s user, 0.41 s system, max RSS 13,582,336 bytes. Both files recovered at 3,600 seconds, Call 440 Hz, Mic 660 Hz, combined size 230,400,088 bytes. This supports 16 kHz 16-bit mono as the initial storage format. Speech intelligibility, clock drift on hardware, physical unplug, sleep and permissions require manual tests.
