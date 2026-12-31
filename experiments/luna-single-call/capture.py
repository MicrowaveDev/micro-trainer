"""One reservation per Luna case and variant in a trusted private run."""
import json
import os
import stat
from dataclasses import dataclass
from hashlib import sha256
from pathlib import Path


def encode(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True,
                      separators=(",", ":"), allow_nan=False).encode()


MAX_RESPONSE = 96 * 1024


@dataclass(frozen=True)
class Attempt:
    revision: str
    origin: str
    case: str
    variant: str
    reference: bytes
    sources: tuple  # ordered (document key, block key) pairs
    request: bytes

    def freeze(self):
        def label(value):
            return type(value) is str and bool(value.strip())

        if not (all(map(label, (self.revision, self.case, self.variant)))
                and self.origin in ("synthetic", "authorized")
                and type(self.reference) is bytes and self.reference
                and type(self.request) is bytes and 0 < len(self.request) <= 16000
                and type(self.sources) is tuple and 1 <= len(self.sources) <= 10
                and all(type(pair) is tuple and len(pair) == 2 and all(map(label, pair))
                        for pair in self.sources)
                and len(set(self.sources)) == len(self.sources)):
            raise ValueError("invalid freeze")
        return encode(dict(version=1, revision=self.revision, origin=self.origin,
                           case=self.case, variant=self.variant, sources=self.sources,
                           reference_sha256=sha256(self.reference).hexdigest(),
                           request_sha256=sha256(self.request).hexdigest()))

    def directory(self, run):
        return Path(run) / sha256(encode([self.case, self.variant])).hexdigest()


def _private(path, kind):
    info = path.lstat()
    if not kind(info.st_mode) or (os.name == "posix" and
            (info.st_uid != os.getuid() or info.st_mode & 0o077)):
        raise ValueError("unsafe capture path")


def _check_run(run):
    run = Path(run)
    _private(run, stat.S_ISDIR)
    root = run.resolve(strict=True)
    for parent in (root, *root.parents):
        try:
            (parent / ".git").lstat()
        except FileNotFoundError:
            continue
        raise ValueError("capture inside Git")


def _write(path, data):
    with os.fdopen(os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY |
                           getattr(os, "O_BINARY", 0), 0o600), "wb") as file:
        file.write(data)
        file.flush()
        os.fsync(file.fileno())


def _read(path, limit):
    _private(path, stat.S_ISREG)
    with path.open("rb") as file:
        data = file.read(limit + 1)
    if len(data) > limit:
        raise ValueError("oversize capture")
    return data


def _completion(frozen, response):
    return encode(dict(freeze_sha256=sha256(frozen).hexdigest(),
                       response_sha256=sha256(response).hexdigest()))


def record(run, attempt, send):
    """send(bytes) must dispatch once and return (HTTP status, raw body bytes)."""
    try:
        _check_run(run)
        frozen = attempt.freeze()
        folder = attempt.directory(run)
        folder.mkdir(mode=0o700)
        _write(folder / "freeze.json", frozen)
        _write(folder / "request", attempt.request)
        status, response = send(attempt.request)
        if type(status) is not int or not 200 <= status < 300 or type(response) is not bytes:
            raise ValueError
        if len(response) > MAX_RESPONSE:
            raise ValueError
        _write(folder / "response", response)
        _write(folder / "complete.json", _completion(frozen, response))
        return response
    except Exception:
        raise ValueError("capture failed or already reserved, stop") from None


def replay(run, attempt):
    """Require independent inputs. Never dispatch or repair incomplete attempts."""
    try:
        _check_run(run)
        frozen = attempt.freeze()
        folder = attempt.directory(run)
        _private(folder, stat.S_ISDIR)
        response = _read(folder / "response", MAX_RESPONSE)
        complete = _completion(frozen, response)
        for name, expected in (("freeze.json", frozen), ("request", attempt.request),
                               ("complete.json", complete)):
            if _read(folder / name, len(expected)) != expected:
                raise ValueError
        return response
    except Exception:
        raise ValueError("incomplete or inconsistent capture") from None
