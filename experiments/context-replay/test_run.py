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

    def test_both_channels_must_be_complete(self):
        import tempfile
        import wave
        from pathlib import Path
        from run import verify_tracks

        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            (d / "replay").mkdir()

            def save(path, data):
                with wave.open(str(path), "wb") as track:
                    track.setparams((1, 2, 16000, 0, "NONE", ""))
                    track.writeframes(data)

            for channel in ("Call", "Mic"):
                save(d / "replay" / (channel + ".wav"), bytes(100))
                save(d / (channel.lower() + ".wav"), bytes(100))
            verify_tracks(d, d)
            for data in (bytes(98), bytes([1]) * 100):
                save(d / "mic.wav", data)
                with self.assertRaises(RuntimeError):
                    verify_tracks(d, d)

    def test_expired_jobs_do_not_reach_model_and_full_queue_can_stop(self):
        import queue
        import threading
        import time
        from unittest.mock import Mock, patch
        from run import select

        llm = Mock()
        pipe = SimpleNamespace(stdin=StringIO(), stdout=StringIO("ready\n"))
        jobs = queue.Queue(maxsize=1)
        stopped = threading.Event()
        jobs.put_nowait(({}, [], time.monotonic() - 3))
        with patch.dict("sys.modules", llm=llm):
            process = select(pipe, [], "B", jobs, StringIO(), stopped)
        worker = threading.Thread(target=process, args=(None,), daemon=True)
        worker.start()
        deadline = time.monotonic() + 1
        while not jobs.empty() and time.monotonic() < deadline:
            time.sleep(0.01)
        self.assertTrue(jobs.empty())
        stopped.set()
        worker.join(timeout=1)
        self.assertFalse(worker.is_alive())
        self.assertEqual(llm.generate.call_count, 1)  # Warm-up only
        self.assertEqual(pipe.stdin.getvalue(), "")
        jobs.put_nowait(({}, [], time.monotonic()))
        process(None)
        self.assertTrue(jobs.full())


if __name__ == "__main__":
    unittest.main()
