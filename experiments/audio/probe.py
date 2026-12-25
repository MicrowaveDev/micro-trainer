"""Offline WAV feasibility probe. No input devices. Python 3.9+."""
import argparse
import array
import math
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import wave

RATE = 16000
TONES = {"call": 440, "mic": 660}


def header(out, samples):
    stream = wave.open(out, "wb")
    stream.setparams((1, 2, RATE, samples, "NONE", "not compressed"))
    return stream


def write(folder, seconds):
    streams = []
    for name, hz in TONES.items():
        dest = open(folder / (name + ".wav"), "xb")
        signal = array.array("h", (round(12000 * math.sin(2 * math.pi * hz * i / RATE))
                                  for i in range(RATE)))
        if sys.byteorder == "big":
            signal.byteswap()
        streams.append((dest, header(dest, 0), signal))
    for tick in range(seconds):
        for dest, stream, signal in streams:
            stream.writeframesraw(signal)
            if tick % 2:
                dest.flush()
                os.fsync(dest.fileno())
    # Terminate with stale headers and an incomplete last PCM sample.
    for dest, _, _ in streams:
        dest.write(b"\xff")
        dest.flush()
    os._exit(51)


def recover(path):
    # Only for the known 44-byte PCM fixture produced by write().
    with path.open("r+b") as f:
        size = os.fstat(f.fileno()).st_size
        frames = (size - 44) // 2
        f.truncate(44 + 2 * frames)
        import struct
        for offset, length in [(4, 36 + 2 * frames), (40, 2 * frames)]:
            f.seek(offset)
            f.write(struct.pack("<I", length))


def run(seconds):
    start = time.monotonic()
    size = 0
    with tempfile.TemporaryDirectory() as temp:
        result = subprocess.run([sys.executable, __file__, "--writer", temp, "--seconds", str(seconds)])
        assert result.returncode == 51
        for name, hz in TONES.items():
            path = pathlib.Path(temp) / (name + ".wav")
            size += path.stat().st_size - 1
            recover(path)
            with wave.open(str(path)) as src:
                assert src.getnframes() == RATE * seconds
                data = array.array("h", src.readframes(RATE))
                if sys.byteorder == "big":
                    data.byteswap()
                crossings = sum(a <= 0 < b for a, b in zip(data, data[1:]))
                assert crossings == hz
                src.setpos(RATE * (seconds - 1))
                assert len(src.readframes(RATE)) == RATE * 2
                print(name, "seconds", seconds, "Hz", crossings)
    print("bytes", size, "wall_s", round(time.monotonic() - start, 3))


if __name__ == "__main__":
    args = argparse.ArgumentParser()
    args.add_argument("--writer", type=pathlib.Path)
    args.add_argument("--seconds", type=int, default=10)
    options = args.parse_args()
    if not 1 <= options.seconds <= 3600:
        args.error("choose 1 to 3600 seconds")
    if options.writer:
        write(options.writer, options.seconds)
    run(options.seconds)
