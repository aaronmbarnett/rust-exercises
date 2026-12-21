"""Generic test-harness core for a build-your-own-X course.

Domain harnesses (tester/harness.py) import from here and add the client side
of the domain: a socket client, a pseudo-terminal driver, fixture builders.
Standard library only, Python 3.8+.
"""

import json
import os
import random
import re
import signal
import socket
import string
import subprocess
import tempfile
import time
from unittest import SkipTest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


class Fail(Exception):
    """A test assertion failed. The message is shown to the student."""


def skip(reason):
    """Skip a check that can't run here (a missing tool, a port in use). The runner says so."""
    raise SkipTest(reason)


def show(data, limit=400, indent="        | "):
    """Render bytes or text readably, making \\r, \\n, \\t and control bytes visible."""
    if data is None:
        return indent + "<nothing>"
    if isinstance(data, str):
        data = data.encode("utf-8", "replace")
    cut = len(data) > limit
    data = data[:limit]
    out = []
    for b in data:
        c = chr(b)
        if c == "\\":
            out.append("\\\\")
        elif c == "\r":
            out.append("\\r")
        elif c == "\n":
            out.append("\\n\n")
        elif c == "\t":
            out.append("\\t")
        elif 32 <= b < 127:
            out.append(c)
        else:
            out.append("\\x%02x" % b)
    lines = "".join(out).split("\n")
    if len(lines) > 1 and lines[-1] == "":
        lines.pop()
    text = "\n".join(indent + ln for ln in lines) if lines else indent + "<empty>"
    if cut:
        text += "\n" + indent + "... (truncated)"
    return text


class TrackedRandom(random.Random):
    """A seeded random generator that remembers whether a test used it.

    Every other method (randint, choice, shuffle, sample, randbytes, ...) goes
    through random() or getrandbits(), so overriding those two is enough.
    """

    used = False

    def random(self):
        self.used = True
        return super().random()

    def getrandbits(self, k):
        self.used = True
        return super().getrandbits(k)


def rand_word(rng, n=None):
    n = n or rng.randint(4, 10)
    return "".join(rng.choice(string.ascii_lowercase) for _ in range(n))


def free_port():
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    port = s.getsockname()[1]
    s.close()
    return port


def signal_name(code):
    """Name for a negative subprocess return code."""
    try:
        return signal.Signals(-code).name
    except (ValueError, AttributeError):
        return "signal %d" % -code


def describe_status(code):
    if code is None:
        return "still running"
    if code < 0:
        return "killed by %s" % signal_name(code)
    return "exit status %d" % code


# Regular expressions for reports that mean "the program has a bug" even when
# its output looked right: sanitizers, race detectors, panics. course.json can
# replace them with "report_markers" (see the language profile). Keep them
# specific: a pattern that ordinary program output can match causes false failures.
DEFAULT_REPORT_MARKERS = [
    r"ERROR: AddressSanitizer", r"^.*:\d+:\d+: runtime error:", r"ERROR: LeakSanitizer",
    r"WARNING: ThreadSanitizer", r"ERROR: MemorySanitizer",
]


def _load_markers():
    try:
        with open(os.path.join(ROOT, "course.json")) as f:
            markers = json.load(f).get("report_markers")
    except (OSError, ValueError):
        markers = None
    return [re.compile(m, re.MULTILINE) for m in (markers or DEFAULT_REPORT_MARKERS)]


REPORT_MARKERS = _load_markers()


def sanitizer_excerpt(text, lines=25):
    """The start of the first sanitizer, race, or panic report in text, or None."""
    for marker in REPORT_MARKERS:
        m = marker.search(text)
        if m:
            start = text.rfind("\n", 0, m.start()) + 1
            return "\n".join(text[start:].splitlines()[:lines])
    return None


class Process:
    """A long-running program under test (a server, a shell, a REPL).

    Output goes to a log file so it never blocks; domain harnesses that need to
    read stdout interactively should pass their own stdin/stdout (for example a
    pty) through `popen_kwargs`.
    """

    def __init__(self, ctx, args, env=None, cwd=None, **popen_kwargs):
        self.ctx = ctx
        self.args = args
        self.stopped = False
        self.log_path = os.path.join(ctx.tmp, "process-%d.log" % len(ctx.processes))
        self.log_file = open(self.log_path, "wb")
        cmd = ctx.command + list(args)
        ctx.log("$ " + " ".join(cmd))
        full_env = ctx.environment(env)
        popen_kwargs.setdefault("stdin", subprocess.DEVNULL)
        popen_kwargs.setdefault("stdout", self.log_file)
        popen_kwargs.setdefault("stderr", subprocess.STDOUT if popen_kwargs["stdout"] is self.log_file
                                else self.log_file)
        self.proc = subprocess.Popen(cmd, env=full_env, cwd=cwd or ctx.tmp, **popen_kwargs)
        ctx.processes.append(self)

    @property
    def pid(self):
        return self.proc.pid

    def output(self):
        if not self.log_file.closed:
            self.log_file.flush()
        with open(self.log_path, "rb") as f:
            return f.read().decode("utf-8", "replace")

    def output_tail(self, lines=15):
        out = self.output().strip()
        if not out:
            return ""
        tail = out.splitlines()[-lines:]
        return "\n      program output:\n" + "\n".join("        | " + ln for ln in tail)

    def alive(self):
        return self.proc.poll() is None

    def describe_exit(self):
        return describe_status(self.proc.poll())

    def wait_until(self, ready, timeout=3.0, what="the program to become ready"):
        """Poll `ready()` until it returns true; fail if the process exits first."""
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if not self.alive():
                raise Fail("the program exited during startup (%s).%s" % (self.describe_exit(), self.output_tail()))
            if ready():
                return
            time.sleep(0.05)
        raise Fail("timed out after %.0fs waiting for %s.%s" % (timeout, what, self.output_tail()))

    def wait_for_port(self, port, timeout=3.0):
        def ready():
            try:
                socket.create_connection(("127.0.0.1", port), timeout=0.2).close()
                return True
            except OSError:
                return False
        self.wait_until(ready, timeout, "the program to listen on port %d" % port)

    def stop(self):
        self.stopped = True
        if self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(1.0)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
        if not self.log_file.closed:
            self.log_file.close()


class Result:
    def __init__(self, args, code, stdout, stderr):
        self.args, self.code, self.stdout, self.stderr = args, code, stdout, stderr

    def expect_exit(self, code):
        if self.code != code:
            raise Fail("`%s`: expected exit status %d, got %s%s" % (
                " ".join(self.args), code, describe_status(self.code), self._streams()))

    def expect_stdout(self, expected):
        if self.stdout != expected:
            raise Fail("`%s`: wrong output.\n      expected:\n%s\n      got:\n%s" % (
                " ".join(self.args), show(expected), show(self.stdout)))

    def _streams(self):
        out = ""
        if self.stdout:
            out += "\n      stdout:\n" + show(self.stdout)
        if self.stderr:
            out += "\n      stderr:\n" + show(self.stderr)
        return out


class Context:
    """Per-test state: temp directory, processes, a seeded RNG, and a log of every step.

    `command` is the argv prefix that runs the student's program (from "run" in
    course.json, with paths made absolute). Use `ctx.rng` for every random
    choice, so that a failure can be replayed with ./course test N --only --seed S.
    """

    def __init__(self, command, verbose=False, env=None, seed=None):
        self.command = list(command)
        self.verbose = verbose
        self.extra_env = dict(env or {})
        self.rng = TrackedRandom(seed)
        self._directory = tempfile.TemporaryDirectory(prefix="course-test-")
        self.tmp = self._directory.name
        self.processes = []
        self.cleanups = []
        self.messages = []
        self.expect_exit = False
        self.sanitizer_reports = []

    @property
    def used_random(self):
        return self.rng.used

    def environment(self, env=None):
        """The environment for the program: ours, then the variant's, then the test's."""
        full = dict(os.environ)
        full.update({k: v.replace("{root}", ROOT) for k, v in self.extra_env.items()})
        if env:
            full.update(env)
        return full

    def log(self, msg):
        self.messages.append(msg)

    def path(self, *parts):
        return os.path.join(self.tmp, *parts)

    def write_file(self, name, data):
        p = self.path(name)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "wb" if isinstance(data, bytes) else "w") as f:
            f.write(data)
        return p

    def start(self, args=(), **kw):
        """Start a long-running program. Domain harnesses wrap this."""
        return Process(self, args, **kw)

    def run(self, args=(), input=b"", timeout=5.0, env=None, cwd=None):
        """Run the program to completion and return a Result."""
        cmd = self.command + list(args)
        self.log("$ " + " ".join(cmd) + (("  (stdin: %d bytes)" % len(input)) if input else ""))
        full_env = self.environment(env)
        if isinstance(input, str):
            input = input.encode()
        try:
            p = subprocess.run(cmd, input=input, capture_output=True, timeout=timeout, env=full_env,
                               cwd=cwd or self.tmp)
        except subprocess.TimeoutExpired:
            raise Fail("`%s` did not finish within %.0fs" % (" ".join(cmd), timeout))
        stdout = p.stdout.decode("utf-8", "replace")
        stderr = p.stderr.decode("utf-8", "replace")
        excerpt = sanitizer_excerpt(stderr)
        if excerpt:
            self.sanitizer_reports.append(excerpt)
        if p.returncode < 0:
            raise Fail("`%s` crashed (%s).%s" % (" ".join(cmd), describe_status(p.returncode),
                                                  Result(list(args), 0, stdout, stderr)._streams()))
        self.log("  -> %s, %d bytes stdout, %d bytes stderr" % (describe_status(p.returncode),
                                                               len(stdout), len(stderr)))
        return Result(list(args), p.returncode, stdout, stderr)

    def run_expect_failure(self, args, timeout=2.0):
        """The program must exit non-zero, with a message, and not crash."""
        r = self.run(args, timeout=timeout)
        if r.code == 0:
            raise Fail("`%s`: expected a non-zero exit status, got 0" % " ".join(args))
        if not r.stderr.strip():
            raise Fail("`%s`: exited with status %d but printed no error message on stderr%s"
                       % (" ".join(args), r.code, r._streams()))
        return r

    def crash_text(self):
        for p in self.processes:
            if not p.alive() and not p.stopped and not self.expect_exit:
                return "\n      the program is no longer running (%s).%s" % (p.describe_exit(), p.output_tail())
        return ""

    def finish(self):
        """Raise Fail if a program crashed or a sanitizer complained, then remove the temp directory."""
        try:
            self._finish_processes()
        finally:
            # Keep logs available until the last process and sanitizer checks.
            self._directory.cleanup()

    def _finish_processes(self):
        for fn in reversed(self.cleanups):
            try:
                fn()
            except Exception:  # noqa: BLE001 - cleanup must not mask results
                pass
        died = []
        for p in self.processes:
            if not p.alive() and not p.stopped and not self.expect_exit:
                died.append("the program died during the test (%s).%s" % (p.describe_exit(), p.output_tail()))
        for p in self.processes:
            p.stop()
            excerpt = sanitizer_excerpt(p.output())
            if excerpt:
                self.sanitizer_reports.append(excerpt)
        if self.sanitizer_reports:
            raise Fail("your program reported a bug (sanitizer, race detector, or panic):\n" +
                       "\n".join("        | " + ln for ln in self.sanitizer_reports[0].splitlines()))
        if died:
            raise Fail(died[0])


class Stage:
    def __init__(self, number, title, doc):
        self.number = number
        self.title = title
        self.doc = doc
        self.tests = []

    def test(self, description):
        def wrap(fn):
            self.tests.append((description, fn))
            return fn
        return wrap
