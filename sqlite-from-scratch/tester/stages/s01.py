from ..harness import Stage, finish, script, session, start

stage = Stage(1, "Run a database shell", "stages/01-shell.md")


@stage.test("print one prompt and stop at .exit, ignoring later lines")
def exit_command(ctx):
    script(ctx, ".exit\n.tables\n", "db> ")


@stage.test("flush each prompt before waiting for input, including after a blank line")
def prompts(ctx):
    session(ctx, (".tables", "users"), ("", ""), (" \t ", ""),
            ("  .tables\t", "users"), ("\u2003.tables", "users"))


@stage.test("distinguish EOF from a blank line and process a final line without LF")
def eof(ctx):
    script(ctx, "", "db> ")
    script(ctx, ".tables\r\n\n.tables", "db> users\ndb> db> users\ndb> ")
    script(ctx, "\t.exit  \r\n.tables\n", "db> ")
    script(ctx, ".exit", "db> ")


@stage.test("reject extra arguments before printing a prompt or handling input")
def arguments(ctx):
    # The shell must reject a bad invocation even when no input has arrived.
    db = start(ctx, ("--help",))
    finish(ctx, db, "", status=2, stderr="usage: db\n")
    for args in [("--help",), ("",), ("a", "b")]:
        ctx.log(f"arguments: {args!r}")
        script(ctx, ".exit\n", "", args=args, status=2, stderr="usage: db\n")


@stage.test("reject unknown commands and extra words, then continue")
def recover(ctx):
    for line in [".EXIT", ".exit now", ".tables .tables", ".table", "oops", ".exit\0",
                 ".exit;", ".tables # comment", "'.exit'", r"\.exit", "%2Eexit"]:
        script(ctx, line + "\n", "db> error: syntax\ndb> ")
    session(ctx, (".exit now", "error: syntax"), (".tables", "users"))
