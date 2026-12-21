from ..harness import Stage, session

stage = Stage(3, "Store and scan rows", "stages/03-table.md")


@stage.test("start empty, keep rows across scans, and start empty again on restart")
def lifetime(ctx):
    session(ctx,
            ("select", "rows 0"),
            ("insert 0007 Ada", "ok"),
            ("select", "7 Ada\nrows 1"),
            (".tables", "users"),
            ("", ""),
            ("select", "7 Ada\nrows 1"))
    session(ctx, ("select", "rows 0"))


@stage.test("scan in numeric order, preserving spelling and allowing shared names")
def scan(ctx):
    session(ctx,
            ("insert 4294967295 Zoë_2", "ok"),
            ("\tinsert  10\u2003Li ", "ok"),
            ("insert 1 Li", "ok"),
            ("insert 2 éééééééé", "ok"),
            ("select", "1 Li\n2 éééééééé\n10 Li\n4294967295 Zoë_2\nrows 4"))


@stage.test("previews never add rows, check duplicates or change an existing row")
def preview(ctx):
    session(ctx,
            ("explain insert 7 Ada", "insert users 7 Ada"),
            ("select", "rows 0"),
            ("insert 7 Ada", "ok"),
            ("explain insert 007 Lin", "insert users 7 Lin"),
            ("explain insert 007 bad!", "error: name"),
            ("explain select", "scan users"),
            ("select", "7 Ada\nrows 1"))


@stage.test("reject duplicate numeric IDs without replacing or losing either stored row")
def duplicate(ctx):
    session(ctx,
            ("insert 7 Ada", "ok"),
            ("insert 2 Bo", "ok"),
            ("insert 007 Lin", "error: duplicate"),
            ("select", "2 Bo\n7 Ada\nrows 2"),
            ("insert 7 Ada", "error: duplicate"),
            ("select", "2 Bo\n7 Ada\nrows 2"))


@stage.test("check shape, ID and name before uniqueness, preserving data on every error")
def precedence(ctx):
    cases = [
        ("insert 007 bad! extra", "syntax"), ("insert 007 bad!", "name"),
        ("insert +7 bad!", "id"), ("insert 7", "syntax"), ("insert 0 A", "id"),
        ("insert 4294967296 A", "id"), ("insert 8 ééééééééa", "name"),
        ("insert 8 A\0B", "name"), ("insert 8 Bo extra", "syntax"),
        ("select extra", "syntax"), (".exit now", "syntax"), ("INSERT 8 Bo", "syntax"),
    ]
    for line, error in cases:
        session(ctx, ("insert 7 Ada", "ok"), (line, "error: " + error),
                ("select", "7 Ada\nrows 1"), ("insert 8 Bo", "ok"),
                ("select", "7 Ada\n8 Bo\nrows 2"))


@stage.test("scan a shuffled set after more inserts")
def shuffled(ctx):
    ids = list(range(1, 13))
    ctx.rng.shuffle(ids)
    turns = [(f"insert {i} user_{i}", "ok") for i in ids]
    expected = "".join(f"{i} user_{i}\n" for i in sorted(ids))
    session(ctx, *turns, ("select", expected + f"rows {len(ids)}"))
