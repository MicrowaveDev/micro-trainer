"""Synthetic, offline checks for the paired scorer."""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import score189


def fixture():
    rows = []
    for group, n in (("direct", 6), ("composite", 9), ("negative", 9), ("near", 33),
                     ("distant", 33), ("conversational", 33), ("hard", 33), ("unrelated", 33)):
        for i in range(n):
            expected = [i + 1]
            if group == "composite":
                expected = [1, 10]
            if group in ("hard", "unrelated", "negative"):
                expected = []
            rows.append(dict(id=f"q{len(rows)+1:03d}", group=group, expected=expected,
                             candidates=list(range(10, 0, -1)), raw=None))
    return rows


def body(kind, choice=0, sources=()):
    claims = [dict(sentence="PRIVATE SENTENCE", sources=s) for s in sources]
    payload = dict(kind=kind, choice=choice, claims=claims)
    message = dict(type="message", role="assistant", status="completed",
                   content=[dict(type="output_text", text=json.dumps(payload))])
    return json.dumps(dict(status="completed", output=[message]))


class ScoreTests(unittest.TestCase):
    def test_partial_run(self):
        rows = fixture()
        for i, raw in enumerate([
            body("card", 10), body("card", 1), body("abstain"), body("draft", 0, [[7]]),
            "", body("card", 11), body("draft", 0, [[10, 3], [1, 3]]),
            body("draft", 0, [[1]]), body("card", 1)
        ]):
            rows[i]["raw"] = raw
        rows[15]["raw"] = body("abstain")
        rows[16]["raw"] = body("draft", 0, [[1]])
        rows[-1]["raw"] = body("card", 2)
        report = score189.score(rows)
        self.assertNotIn("PRIVATE", json.dumps(report))
        self.assertEqual(report["compat"], report["strict_v1"])
        totals = report["compat"]["all"]
        for key, value in dict(total=189, attempted=12, unsent=177, valid=10,
                               technical_invalid=2, false_accept=2, false_draft=1,
                               false_card=1, correct_abstention=1, false_abstention=1,
                               exact_card=1, wrong_card=2, draft=3, drafts_for_review=4,
                               composite_both_cited=1).items():
            self.assertEqual(totals[key], value, key)
        categories = report["compat"]["categories"]
        self.assertEqual(categories["direct"]["total"], 105)
        self.assertEqual(categories["negative"]["total"], 75)
        self.assertEqual(report["compat"]["groups"]["unrelated"]["false_card"], 1)
        checks = {r["id"]: r["compat"] for r in report["review"]}
        self.assertEqual(checks["q002"]["card"], 10)
        self.assertEqual(checks["q007"]["citations"], [[1, 8], [10, 8]])
        self.assertEqual(checks["q008"]["missing_expected"], [1])
        self.assertEqual(report["paired"]["both_invalid"], 2)

    def test_rescues(self):
        rows = fixture()
        rows[0]["raw"] = body("draft", 10, [[10]])
        rows[1]["raw"] = body("draft", 10, [[9]])
        rows[15]["raw"] = body("draft", 1, [[1]])
        report = score189.score(rows)
        self.assertEqual(report["paired"]["rescued"], 2)
        self.assertEqual(report["paired"]["unsafe_rescues"], 1)
        self.assertEqual(report["compat_rules"]["mixed_draft_to_card"], 2)
        self.assertEqual(report["strict_v1"]["all"]["technical_invalid"], 3)
        self.assertEqual(report["compat"]["all"]["technical_invalid"], 1)
        self.assertEqual(report["review"][0]["compat"], dict(outcome="exact_card", card=1))

    def test_reader_regression(self):
        rows = fixture()
        rows[0]["raw"] = rows[1]["raw"] = body("card", 10)
        with patch.object(score189.compat, "parse", side_effect=[
                (dict(kind="card", choice=9, claims=[]), "strict_v1"), ValueError()]):
            paired = score189.score(rows)["paired"]
        self.assertEqual(paired["changed_valid"], 1)
        self.assertEqual(paired["lost_valid"], 1)
        self.assertEqual(paired["unsafe_changes"], 2)

    def test_invalid_inputs(self):
        for change in (dict(extra=1), dict(group=[]), dict(group="near"), dict(id="q002"),
                       dict(expected=[]), dict(expected=[True]), dict(expected=[34]),
                       dict(candidates=[1]*10), dict(candidates=list(range(10))),
                       dict(candidates=[1.0]+list(range(2, 11))), dict(raw={})):
            rows = fixture()
            rows[0].update(change)
            with self.assertRaises(ValueError):
                score189.score(rows)
        with self.assertRaises(ValueError):
            score189.score(fixture()[:-1])
        rows = fixture()
        rows[24]["expected"] = [2]
        with self.assertRaises(ValueError):
            score189.score(rows)

    def test_cli(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "PRIVATE.json"
            cmd = [sys.executable, "-B", score189.__file__, str(path)]
            rows = fixture()
            rows[0]["raw"] = body("draft", 0, [[1]])
            path.write_text(json.dumps(rows))
            run = subprocess.run(cmd, capture_output=True, check=True)
            self.assertEqual(json.loads(run.stdout), score189.score(rows))
            self.assertNotIn(b"PRIVATE", run.stdout + run.stderr)
            path.write_text(json.dumps(rows).replace('"raw":', '"raw":"PRIVATE","raw":', 1))
            run = subprocess.run(cmd, capture_output=True)
            self.assertNotEqual(run.returncode, 0)
            self.assertFalse(run.stdout)
            self.assertNotIn(b"PRIVATE", run.stderr)


if __name__ == "__main__":
    unittest.main()
