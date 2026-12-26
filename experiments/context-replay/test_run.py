import unittest
from run import history, prompt, retrieve
from io import StringIO
from types import SimpleNamespace


class ReplayTest(unittest.TestCase):
    def test_available_context(self):
        turns = [dict(turnId=str(i), endMs=i, channel="Mic" if i%2 else "Call",
                      text=str(i), revision=1) for i in range(10)]
        turns.append(dict(turns[6], revision=2))
        context = history(turns, dict(turnId="8", startMs=8))
        self.assertEqual([x["text"] for x in context], list("234567"))
        self.assertEqual(context[-2]["revision"], 2)
        self.assertIn("candidate", prompt("now", context, []))

    def test_raw_query_and_order(self):
        pipe = SimpleNamespace(stdin=StringIO(), stdout=StringIO("[1,2,5,0,4]\n"))
        self.assertEqual(retrieve(pipe, "now"), [1, 2, 5, 0, 4])
        self.assertEqual(pipe.stdin.getvalue(), '"now"\n')


if __name__ == "__main__":
    unittest.main()
