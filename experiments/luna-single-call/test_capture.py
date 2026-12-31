import os
import tempfile
import traceback
import unittest
from dataclasses import replace
from pathlib import Path
from unittest.mock import Mock

from capture import MAX_RESPONSE, record, replay
from capture_demo import plan, replies


class CaptureTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.run_dir = Path(temp.name)
        self.a, _ = next(plan())
        self.folder = self.a.directory(self.run_dir)
        self.send = Mock(return_value=(200, b"\xff\r\n"))

    def test_exact_bytes_and_reservation_order(self):
        observed = []

        def send(data):
            observed.append((data, (self.folder / "request").read_bytes(),
                             (self.folder / "freeze.json").read_bytes(),
                             sorted(p.name for p in self.folder.iterdir())))
            return 201, b"\xff\r\n"

        record(self.run_dir, self.a, send)
        self.assertEqual(observed, [(self.a.request, self.a.request, self.a.freeze(),
                                     ["freeze.json", "request"])])
        self.assertEqual(replay(self.run_dir, next(plan())[0]), b"\xff\r\n")
        if os.name == "posix":
            for path in (self.folder, *self.folder.iterdir()):
                self.assertEqual(path.stat().st_mode & 0o077, 0)

    def test_four_independent_reads(self):
        frozen = list(plan())
        self.send.side_effect = [(200, raw) for raw in replies()]
        for attempt, _ in frozen:
            record(self.run_dir, attempt, self.send)
        self.assertEqual([replay(self.run_dir, a) for a, _ in plan()], list(replies()))
        self.assertEqual(self.send.call_count, 4)

    def test_changed_inputs_and_duplicate(self):
        record(self.run_dir, self.a, self.send)
        for changes in (dict(reference=b"other"), dict(request=self.a.request + b" "),
                        dict(sources=self.a.sources[::-1]), dict(origin="authorized"),
                        dict(revision="v2")):
            changed = replace(self.a, **changes)
            self.assertRaises(ValueError, replay, self.run_dir, changed)
            self.assertRaises(ValueError, record, self.run_dir, changed, self.send)
        self.assertRaises(ValueError, record, self.run_dir, self.a, self.send)
        self.send.assert_called_once_with(self.a.request)
        record(self.run_dir, replace(self.a, variant="other"), self.send)
        self.assertEqual(self.send.call_count, 2)

    def test_missing_and_modified_files(self):
        record(self.run_dir, self.a, self.send)
        for name in ("request", "response", "freeze.json", "complete.json"):
            path = self.folder / name
            original = path.read_bytes()
            path.write_bytes(b"!" + original[1:])
            self.assertRaises(ValueError, replay, self.run_dir, self.a)
            path.unlink()
            self.assertRaises(ValueError, replay, self.run_dir, self.a)
            path.touch(mode=0o600)
            path.write_bytes(original)
        self.assertEqual(replay(self.run_dir, self.a), b"\xff\r\n")

    def test_interruption_is_unresolved(self):
        self.send.side_effect = TimeoutError("sensitive detail")
        with self.assertRaises(ValueError) as error:
            record(self.run_dir, self.a, self.send)
        self.assertNotIn("sensitive", "".join(traceback.format_exception(
            ValueError, error.exception, None)))
        self.assertEqual(sorted(p.name for p in self.folder.iterdir()), ["freeze.json", "request"])
        self.assertRaises(ValueError, replay, self.run_dir, self.a)
        self.assertRaises(ValueError, record, self.run_dir, self.a, self.send)
        self.send.assert_called_once()

    def test_limits_and_http_errors(self):
        for status, body in [(429, b"private"), (200, b"x" * (MAX_RESPONSE + 1))]:
            attempt = replace(self.a, case=str(status))
            self.send.return_value = status, body
            self.assertRaises(ValueError, record, self.run_dir, attempt, self.send)
            self.assertFalse((attempt.directory(self.run_dir) / "complete.json").exists())
            self.assertRaises(ValueError, replay, self.run_dir, attempt)
            self.assertRaises(ValueError, record, self.run_dir, attempt, self.send)
        self.assertEqual(self.send.call_count, 2)
        self.send.return_value = 200, b"x" * MAX_RESPONSE
        record(self.run_dir, self.a, self.send)
        self.assertEqual(len(replay(self.run_dir, self.a)), MAX_RESPONSE)

    def test_preflight(self):
        for changes in (dict(request=b"x" * 16001), dict(origin="unknown"),
                        dict(sources=self.a.sources[:1] * 2), dict(reference=b"")):
            self.assertRaises(ValueError, record, self.run_dir, replace(self.a, **changes), self.send)
        (self.run_dir / ".git").touch()
        self.assertRaises(ValueError, record, self.run_dir, self.a, self.send)
        self.send.assert_not_called()

    @unittest.skipUnless(os.name == "posix", "POSIX permissions")
    def test_unsafe_storage(self):
        self.run_dir.chmod(0o755)
        self.assertRaises(ValueError, record, self.run_dir, self.a, self.send)
        self.send.assert_not_called()
        self.run_dir.chmod(0o700)
        record(self.run_dir, self.a, self.send)
        path = self.folder / "response"
        path.rename(self.folder / "copy")
        path.symlink_to("copy")
        self.assertRaises(ValueError, replay, self.run_dir, self.a)
