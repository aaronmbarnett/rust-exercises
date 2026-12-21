from ..harness import Stage, session

stage = Stage(2, "Explain a statement", "stages/02-explain.md")


@stage.test("preview scans and inserts, preserving names and normalizing IDs")
def preview(ctx):
    session(ctx,
            ("explain select", "scan users"),
            ("explain insert 1 A", "insert users 1 A"),
            ("  explain\tinsert  0007\u2003Zoë_2 ", "insert users 7 Zoë_2"),
            ("explain insert 4294967295 _", "insert users 4294967295 _"))


@stage.test("check the entire statement shape before checking fields")
def shape(ctx):
    for line in ["explain", "explain .exit", "explain explain select", "EXPLAIN select",
                 "explain SELECT", "explain select 1", "explain select;", "explain insert",
                 "explain insert +1 ", "explain insert 1 Ada Lovelace", "explain insert -1 ! extra"]:
        session(ctx, (line, "error: syntax"))


@stage.test("require ASCII decimal IDs in range, even when the name is invalid too")
def ids(ctx):
    for value in ["+1", "-1", "0", "000", "1.5", "1x", "0x10", "１", "4\0", "4294967296",
                  "999999999999999999999999"]:
        session(ctx, (f"explain insert {value} Ada", "error: id"))
    session(ctx, ("explain insert +1 bad!", "error: id"),
            ("explain insert 000000000000000000001 Ada", "insert users 1 Ada"))


@stage.test("measure names in UTF-8 bytes and reject punctuation and NUL")
def names(ctx):
    for name in ["abcdefghijklmnop", "é" * 8, "李", "_9"]:
        session(ctx, (f"explain insert 9 {name}", f"insert users 9 {name}"))
    for name in ["abcdefghijklmnopq", "é" * 8 + "a", "bad!", "a\0b", "'Ada'", "%41", "Ada;"]:
        session(ctx, (f"explain insert 9 {name}", "error: name"),
                ("explain select", "scan users"))
