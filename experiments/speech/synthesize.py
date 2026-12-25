"""Generate two interleaved-in-time test tracks, never read audio from devices."""
import array
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import wave

cases = json.loads(Path(sys.argv[1]).read_text())
destination = Path(sys.argv[2])
destination.mkdir(parents=True, exist_ok=True)
length = (max(c['endMs'] for c in cases) + 1500) * 16
tracks = {channel: array.array('h', [0]) * length for channel in ('Call', 'Mic')}
labels = []
with tempfile.TemporaryDirectory(dir=destination) as folder:
    aiff = Path(folder) / 'clip.aiff'
    wav = Path(folder) / 'clip.wav'
    for case in cases:
        track = tracks[case['channel']]
        voice = case.get('voice', 'Samantha')
        rate = {'Samantha': '170', 'Milena': '150'}[voice]
        subprocess.run(['say', '-v', voice, '-r', rate, '-o', aiff, '--', case['text']], check=True)
        subprocess.run(['afconvert', '-f', 'WAVE', '-d', 'LEI16@16000', '-c', '1', aiff, wav], check=True)
        with wave.open(str(wav)) as reader:
            samples = array.array('h', reader.readframes(reader.getnframes()))
        # Mark edges by amplitude instead of counting the silence added by say.
        active = [i for i, sample in enumerate(samples) if abs(sample) > 160]
        start = case['startMs'] * 16
        end = start + len(samples)
        assert not any(track[start:end]) and end <= length
        track[start:end] = samples
        labels.append(dict(case, startMs=(start+active[0])//16, endMs=(start+active[-1])//16))
for channel, samples in tracks.items():
    with wave.open(str(destination / (channel+'.wav')), 'wb') as out:
        out.setparams((1, 2, 16000, length, 'NONE', 'not compressed'))
        out.writeframes(samples.tobytes())
(destination / 'labels.json').write_text(json.dumps(labels, indent=2))
