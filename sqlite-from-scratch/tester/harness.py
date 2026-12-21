"""Drive the shell through pipes. Each turn waits for the prompt before typing."""
import os
import select
import subprocess
import time

from .harness_core import Context, Fail, Stage, skip

PROMPT = "db> "
TIMEOUT = 3


def expect_output(ctx, db, expected, *, final=False):
    """Read across short writes. On the final turn also require EOF on stdout."""
    stream = db.proc.stdout
    want = expected.encode()
    received = bytearray()
    deadline = time.monotonic() + TIMEOUT
    while final or len(received) < len(want):
        left = deadline - time.monotonic()
        if left <= 0 or not select.select([stream], [], [], left)[0]:
            if final and received == want:
                why = ("Reject arguments without waiting for stdin." if db.args
                       else "Check that .exit and EOF both end the session.")
                raise Fail(f"stdout matched {want!r}, but db did not close it within "
                           f"{TIMEOUT}s. {why}{db.output_tail()}")
            hint = "" if final else "\n      Flush stdout before waiting for input."
            raise Fail(f"waited {TIMEOUT}s for {want!r}, "
                       f"received {bytes(received)!r}.{hint}{db.output_tail()}")
        chunk = os.read(stream.fileno(), 4096)
        if not chunk:
            break
        received.extend(chunk)
        if not want.startswith(received):
            break
    ctx.log("<- stdout: " + repr(bytes(received[:400])))
    if received != want:
        raise Fail(f"wrong stdout. Expected {want!r}, received {bytes(received[:400])!r}."
                   + db.output_tail())


def send(ctx, db, text):
    ctx.log("-> stdin: " + repr(text))
    try:
        db.proc.stdin.write(text.encode())
        db.proc.stdin.flush()
    except BrokenPipeError:
        raise Fail("db closed stdin before this command." + db.output_tail())


def start(ctx, args=()):
    ctx.expect_exit = True
    db = ctx.start(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    ctx.cleanups.extend([db.proc.stdin.close, db.proc.stdout.close])
    return db


def finish(ctx, db, expected, status=0, stderr=""):
    expect_output(ctx, db, expected, final=True)
    try:
        code = db.proc.wait(TIMEOUT)
    except subprocess.TimeoutExpired:
        raise Fail(f"stdout closed but db did not exit within {TIMEOUT}s." + db.output_tail())
    actual = db.output()
    ctx.log(f"<- {db.describe_exit()}, stderr: {actual[:400]!r}")
    if code != status or actual != stderr:
        raise Fail(f"expected exit status {status} and stderr {stderr!r}, "
                   f"got {db.describe_exit()} and stderr {actual[:400]!r}")


def script(ctx, text, expected, *, args=(), status=0, stderr=""):
    """Send a complete short script, including any data after .exit, then EOF."""
    db = start(ctx, args)
    ctx.log("-> stdin: " + repr(text))
    try:
        with db.proc.stdin as stream:
            stream.write(text.encode())
    except BrokenPipeError:
        # An early exit (e.g. a usage error) can close the pipe before the write.
        pass
    ctx.log("-> EOF")
    finish(ctx, db, expected, status, stderr)


def session(ctx, *turns):
    """Each pair is (one input line, response without the final LF)."""
    db = start(ctx)
    expect_output(ctx, db, PROMPT)
    for command, reply in turns:
        send(ctx, db, command + "\n")
        expect_output(ctx, db, (reply + "\n" if reply else "") + PROMPT)
    send(ctx, db, ".exit\n")
    # Keep stdin open to catch programs that wait for EOF after .exit.
    finish(ctx, db, "")
