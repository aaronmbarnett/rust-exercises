use crate::wire::*;
use std::fs;

fn files(root: &Fixture) -> Server {
    Server::new(&["--directory", root.0.to_str().unwrap()])
}
pub fn downloads() {
    let root = Fixture::new();
    check("require a real directory and opt in to serving files");
    let name = root.0.join("index.HTML");
    fs::write(&name, b"hello").unwrap();
    Server::invalid(&["--directory", name.to_str().unwrap()]);
    Server::invalid(&["--directory", "missing"]);
    Server::new(&[]).get("/files/index.HTML", 404);
    let data = (0..=255u8)
        .cycle()
        .take(2 * 1024 * 1024 + 73)
        .collect::<Vec<_>>();
    fs::create_dir(root.0.join("nested")).unwrap();
    fs::write(root.0.join("nested/bytes.bin"), &data).unwrap();
    let assets = [
        ("style.css", "text/css"),
        ("app.js", "text/javascript"),
        ("notes.txt", "text/plain"),
        ("icon.png", "image/png"),
    ];
    for (file, _) in assets {
        fs::write(root.0.join(file), b"").unwrap();
    }
    let s = files(&root);
    check("serve real files and preserve binary content");
    let r = s.get("/files/index.HTML?version=1", 200);
    r.body("hello");
    assert_eq!(r.field("Content-Type"), "text/html");
    let r = s.get("/files/nested/bytes.bin", 200);
    r.body(data);
    assert_eq!(r.field("Content-Type"), "application/octet-stream");
    check("choose the right media type even when the file is empty");
    for (file, media_type) in assets {
        let r = s.get(&format!("/files/{file}"), 200);
        assert_eq!(r.field("Content-Type"), media_type, "{file}");
        r.body(b"");
    }
    let mut c = s.connect();
    c.send("HEAD /files/index.HTML HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert_eq!(c.response(200, true).field("Content-Length"), "5");
    c.closed();
    check("reject unsafe names after decoding, including symlinks");
    for path in ["/files/", "/files/nested", "/files/missing"] {
        s.get(path, 404);
    }
    s.get("/files/%ff", 400);
    for path in [
        "/files/../x",
        "/files/%2e%2e/x",
        "/files/%2Fx",
        "/files/a%5Cb",
    ] {
        s.get(path, 403);
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&name, root.0.join("alias")).unwrap();
        s.get("/files/alias", 403);
    }
}

pub fn uploads() {
    check("upload, replace and retrieve exact bytes");
    let root = Fixture::new();
    let s = files(&root);
    let name = root.0.join("a file");
    for data in [b"first\xffpayload".as_slice(), b"", b"a\0b"] {
        s.request(post("/files/a%20file", data), 201).body("");
        assert_eq!(fs::read(&name).unwrap(), data);
        s.get("/files/a%20file", 200).body(data);
    }
    check("enforce file policy on writes");
    s.request(post("/files/absent/item", b""), 404);
    s.request(post("/files/sub/../refused", b""), 403);
    assert!(!root.0.join("refused").exists());
    check("disconnected writer leaves the old file and no temporary file");
    let mut c = s.connect();
    c.send("POST /files/a%20file HTTP/1.1\r\nHost: x\r\nContent-Length: 50\r\n\r\npartial");
    c.silent(SHORT);
    assert_eq!(fs::read(&name).unwrap(), b"a\0b");
    c.eof();
    c.closed();
    s.get("/files/a%20file", 200).body(b"a\0b");
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 1);
}

pub fn persistent() {
    check("HTTP/1.1 reuses a socket after ordinary errors and consumes ignored bodies");
    let s = Server::new(&[]);
    let mut c = s.connect();
    c.send("GET /missing HTTP/1.1\r\nHost: x\r\nContent-Length: 4\r\n\r\njunk");
    c.read(404);
    for _ in 0..4 {
        c.send("GET / HTTP/1.1\r\nHost: x\r\n\r\n");
        c.read(200);
    }
    check("preserve a following request in the same read and reply in order");
    c.send("POST /echo HTTP/1.1\r\nHost: x\r\nContent-Length: 2\r\n\r\nhiGET /echo/last HTTP/1.1\r\nHost: x\r\nConnection: keep-alive, ClOsE\r\n\r\n");
    c.read(200).body("hi");
    c.read(200).body("last");
    c.closed();
    check("1.0 closes by default but supports explicit keep-alive");
    let mut c = s.connect();
    c.send("GET / HTTP/1.0\r\nConnection: Keep-Alive\r\n\r\n");
    c.read(200);
    c.send("GET / HTTP/1.0\r\n\r\n");
    c.read(200);
    c.closed();
    check("malformed heads close even when keep-alive was requested");
    let mut c = s.connect();
    c.send("GET / HTTP/1.1\r\nHost: a\r\nHost: b\r\n\r\n");
    c.read(400);
    c.closed();
}
const CHUNK: &str = "POST /echo HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: ChUnKeD\r\n\r\n";
pub fn chunks() {
    check("split sizes and binary data, then continue after the exact terminator");
    let s = Server::new(&[]);
    let mut c = s.connect();
    c.send(CHUNK);
    c.send("a\r");
    c.silent(SHORT);
    c.send(b"\n0123456789\r\n3\r\n\xff\0x\r\n0\r\n\r\nGET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    c.read(200).body(b"0123456789\xff\0x");
    c.read(200);
    c.closed();
    check("malformed framing is terminal, the total decoded size is bounded");
    for (bad, code) in [
        ("z\r\n", 400),
        ("1;ext\r\n", 400),
        ("1\r\nAxx", 400),
        ("0\r\nX: 1\r\n\r\n", 400),
        ("1\r\nx\r\n100000\r\n", 413),
    ] {
        let mut c = s.connect();
        c.send(format!("{CHUNK}{bad}"));
        c.read(code);
        c.closed();
    }
    s.request(
        "POST /echo HTTP/1.0\r\nTransfer-Encoding: chunked\r\n\r\n",
        400,
    );
    s.request("POST /echo HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nTransfer-Encoding: chunked\r\n\r\n",400);
}

pub fn ranges() {
    check("inclusive, open-ended, clamped and suffix ranges");
    let root = Fixture::new();
    fs::write(root.0.join("digits"), b"0123456789").unwrap();
    fs::write(root.0.join("empty"), b"").unwrap();
    let s = files(&root);
    let req = |file: &str, value: &str| {
        format!(
            "GET /files/{file} HTTP/1.1\r\nHost: x\r\nConnection: close\r\nRange: bytes={value}\r\n\r\n"
        )
    };
    for (range, start, end) in [
        ("2-4", 2, 4),
        ("9-", 9, 9),
        ("-3", 7, 9),
        ("7-20", 7, 9),
        ("-99", 0, 9),
    ] {
        let r = s.request(req("digits", range), 206);
        assert_eq!(r.field("Content-Range"), format!("bytes {start}-{end}/10"));
        r.body(&b"0123456789"[start..=end]);
    }
    check("unsatisfiable, ignored and malformed ranges");
    for range in ["10-", "4-2", "-0"] {
        assert_eq!(
            s.request(req("digits", range), 416).field("Content-Range"),
            "bytes */10"
        );
    }
    assert_eq!(
        s.request(req("empty", "0-"), 416).field("Content-Range"),
        "bytes */0"
    );
    for range in ["x-1", "1-2,4-5", "18446744073709551616-"] {
        s.request(req("digits", range), 200).body("0123456789");
    }
    let r = s.request(req("digits", "2-4").replacen("GET", "HEAD", 1), 200);
    assert_eq!(r.field("Content-Length"), "10");
}
