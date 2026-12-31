import unittest

from unittest.mock import patch

from study import evaluate, offline_env, validate


class StudyTest(unittest.TestCase):
    def setUp(self):
        self.cards = [dict(id=i, question=f"Route {i}?", answer=f"Use stop {i}.")
                      for i in range(1, 34)]
        self.cases = []
        self.ranks = []
        for i in range(24):
            if i < 6:
                kind, sources = "direct", [i + 1]
            elif i < 15:
                kind, sources = "composite", [2*i - 5, 2*i - 4]
            else:
                kind, sources = "negative", []
            self.cases.append(dict(id=str(i), kind=kind, sources=sources,
                                   question=f"Travel inquiry {i}?",
                                   facts=[f"Stop {s}" for s in sources]))
            self.ranks.append(dict(id=str(i), title=list(range(1, 11)),
                                   full=list(range(2, 12))))
        times = dict(build_us=50, query_us=list(range(1, 25)))
        self.timing = dict(load_us=100, title=times, full=times)

    def test_complete_recall(self):
        validate(self.cards, self.cases)
        report = evaluate(self.cases, self.ranks, self.timing)
        self.assertEqual(report["title"]["direct"], dict(complete=6, total=6))
        self.assertEqual(report["full"]["direct"], dict(complete=5, total=6))
        # Card 11 alone cannot cover the third composite.
        self.assertEqual(report["full"]["composite"], dict(complete=2, total=9))
        self.assertNotIn("negative", report["title"])
        self.assertEqual(report["title"]["median_us"], 12.5)
        self.assertEqual(report["title"]["p95_us"], 23)

    def test_overlapping_sources(self):
        self.cases[6]["sources"][0] = 1
        with self.assertRaises(ValueError):
            validate(self.cards, self.cases)

    def test_offline_env(self):
        with patch.dict("os.environ", {"OPENAI_KEY": "test", "MT_LUNA_PAID": "YES",
                                       "PATH": "/bin"}, clear=True):
            self.assertEqual(offline_env(), {"PATH": "/bin"})

    def test_bad_mapping(self):
        for bad in [0, 34, 3, True, "1"]:
            self.ranks[0]["full"][0] = bad
            with self.assertRaises(ValueError):
                evaluate(self.cases, self.ranks, self.timing)
        with self.assertRaises(ValueError):
            evaluate(self.cases, self.ranks[::-1], self.timing)


if __name__ == "__main__":
    unittest.main()
