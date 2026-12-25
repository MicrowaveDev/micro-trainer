"""Align synthetic finals by channel/time and preserve misses and extra events."""
import json
import math
import re
import statistics
import sys
from pathlib import Path


def normalize(text):
    return re.findall(r"\w+", text.lower())


def latency(values):
    if not values:
        return None
    return dict(n=len(values), median=statistics.median(values),
                p95=sorted(values)[math.ceil(len(values) * .95)-1])


def evaluate(labels, finals, mode):
    if mode == 'call':
        labels = [r for r in labels if r['channel'] == 'Call']
    labels = sorted(labels, key=lambda x: x['startMs'])
    last_end = {}
    rows = []
    for label in labels:
        channel = label['channel']
        # A match must overlap actual speech on the same channel.
        matches = [t for t in finals if t['channel'] == channel and
                   t['startMs'] < label['endMs'] and t['endMs'] > label['startMs']]
        row = dict(turnId=label['turnId'], channel=channel, events=len(matches),
                   expectedQueries=label['queries'], queries=sum(t['query'] for t in matches),
                   exact=False)
        if matches:
            turn = matches[-1]
            row.update(
                exact=normalize(turn['text']) == normalize(label['text']),
                leadingSilenceMs=turn['startMs'] - last_end.get(channel, 0),
                startErrorMs=turn['startMs']-label['startMs'],
                endErrorMs=turn['endMs']-label['endMs'],
                finalMs=turn['availableMs']-label['endMs'],
                decodeMs=round(turn['computeMs'], 1),
                text=turn['text'],
            )
            last_end[channel] = turn['endMs']
            for matched in matches:
                finals.remove(matched)
        rows.append(row)
    summary = dict(
        expected=len(rows), extras=len(finals),
        missed=sum(r['events'] == 0 for r in rows),
        split=sum(r['events'] > 1 for r in rows),
        exact=sum(r['exact'] for r in rows),
        missedQueries=sum(max(0, r['expectedQueries'] - r['queries']) for r in rows),
        falseQueries=sum(max(0, r['queries'] - r['expectedQueries']) for r in rows)
                     + sum(t['query'] for t in finals),
        callFinalMs=latency([r['finalMs'] for r in rows if r['channel'] == 'Call' and r['events']]),
        callDecodeMs=latency([r['decodeMs'] for r in rows if r['channel'] == 'Call' and r['events']]),
        absStartMs=latency([abs(r['startErrorMs']) for r in rows if r['events']]),
        absEndMs=latency([abs(r['endErrorMs']) for r in rows if r['events']]),
    )
    return dict(summary=summary, rows=rows, extras=finals)


if __name__ == '__main__':
    labels_path, results_path, mode = sys.argv[1:]
    assert mode in ('call', 'both')
    result = evaluate(json.loads(Path(labels_path).read_text()),
                      [json.loads(line) for line in Path(results_path).read_text().splitlines()], mode)
    print(json.dumps(result, indent=2))
