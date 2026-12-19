use crate::wire::*;
use http_server::{ParseError, parse_request_line, write_head};
use std::{
    io::{self, Write},
    net::TcpListener,
};

pub fn listen() {
    check("announce the OS-assigned port, then accept several empty connections");
    {
        let s = Server::new(&[]);
        for _ in 0..4 {
            let mut c = s.connect();
            c.eof();
            c.closed();
        }
    }
    check("use an explicit port and reject an occupied one");
    let occupied = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = occupied.local_addr().unwrap().port().to_string();
    Server::invalid(&["--port", &port]);
    drop(occupied);
    {
        let s = Server::on(&["--port", &port]);
        let mut c = s.connect();
        c.eof();
        c.closed();
    }
    check("reject malformed arguments");
    for value in ["70000", "no", "-1", "+22", "", "80x"] {
        Server::invalid(&["--port", value]);
    }
    Server::invalid(&["--port"]);
    Server::invalid(&["--unknown"]);
    match TcpListener::bind(("127.0.0.1", 4221)) {
        Ok(probe) => {
            drop(probe);
            check("default port 4221");
            let s = Server::on(&[]);
            assert_eq!(s.port(), 4221, "Default to port 4221");
            let mut c = s.connect();
            c.eof();
            c.closed();
        }
        Err(e) if e.kind() == io::ErrorKind::AddrInUse => {
            println!("  Skipped default port check (4221 in use)")
        }
        Err(e) => panic!("Cannot test loopback port 4221 · {e}"),
    }
}

pub fn response() {
    check("wait for data, then reply to GET / and close");
    let s = Server::new(&[]);
    for i in 0..3 {
        let mut c = s.connect();
        if i == 0 {
            c.silent(SHORT);
        }
        c.send(get("/"));
        c.read(200).body(b"");
        c.closed();
    }
}

pub fn framing() {
    let s = Server::new(&[]);
    check("the last CRLF arrives in another read");
    let mut c = s.connect();
    c.send("GET / HTTP/1.1\r\nHo");
    c.silent(SHORT);
    c.send("st: x\r\nConnection: close\r\n\r");
    c.silent(SHORT);
    c.send("\n");
    c.read(200);
    c.closed();
    check("8192 bytes inclusive and the first incomplete head at the limit");
    let mut head = b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\nX: ".to_vec();
    head.resize(8188, b'x');
    let mut full = head.clone();
    full.extend_from_slice(b"\r\n\r\n");
    s.request(full, 200);
    head.extend_from_slice(b"xxxx");
    let mut c = s.connect();
    c.send(&head);
    c.read(431);
    c.closed();
    check("silently discard a truncated head and recover");
    let mut c = s.connect();
    c.send("GET / HTTP/1.1\r\n");
    c.eof();
    c.closed();
    s.get("/", 200);
}

pub fn request_line() {
    check("parse_request_line must return slices of this particular input");
    for line in [
        "GET / HTTP/1.1",
        "X-TEST /file?q=red HTTP/1.0",
        "POST /abc HTTP/1.1",
    ] {
        let owned = line.to_owned();
        let r = parse_request_line(owned.as_bytes()).expect("Valid line");
        for (actual, expected) in [r.method, r.target, r.version]
            .into_iter()
            .zip(owned.split(' '))
        {
            assert_eq!(actual, expected);
            assert_eq!(
                actual.as_ptr(),
                expected.as_ptr(),
                "Borrow {expected:?} directly from the supplied line"
            );
        }
    }
    let s = Server::new(&[]);
    check("route / and unknown paths independently");
    s.get("/", 200);
    s.get("/missing", 404);
    check("distinguish malformed lines from unsupported versions");
    for line in [
        "GE(T / HTTP/1.1",
        "GET  / HTTP/1.1",
        "GET /",
        "GET\t/ HTTP/1.1",
        "GET path HTTP/1.1",
        "GET /#frag HTTP/1.1",
        "GET / http/1.1",
        "GET / HTTP/1.1 x",
        "GET / HTTP/11.1",
    ] {
        assert_eq!(
            parse_request_line(line.as_bytes()).unwrap_err(),
            ParseError::Malformed,
            "{line:?}"
        );
        s.request(
            format!("{line}\r\nHost: x\r\nConnection: close\r\n\r\n"),
            400,
        );
    }
    assert_eq!(
        parse_request_line(b"GET /\xff HTTP/1.1").unwrap_err(),
        ParseError::Malformed
    );
    assert_eq!(
        parse_request_line(b"GET / HTTP/2.0").unwrap_err(),
        ParseError::UnsupportedVersion
    );
    s.request("GET / HTTP/2.0\r\nHost: x\r\n\r\n", 505);
}

pub fn headers() {
    let s = Server::new(&[]);
    check("case-insensitive lookup, whitespace, duplicates and absent User-Agent");
    let r=s.request("GET /user-agent HTTP/1.1\r\nhOSt: x\r\nuser-AGENT:\t rust/1 \t\r\nUser-Agent: second\r\nConnection: close\r\n\r\n",200);
    r.body("rust/1");
    assert_eq!(r.field("Content-Type"), "text/plain");
    s.get("/user-agent", 200).body("");
    s.request(
        b"GET /user-agent HTTP/1.1\r\nHost: x\r\nUser-Agent: \xff\r\nConnection: close\r\n\r\n",
        200,
    )
    .body(b"\xff");
    s.request("GET / HTTP/1.0\r\n\r\n", 200);
    check("reject missing Host and malformed fields");
    s.request("GET / HTTP/1.1\r\n\r\n", 400);
    for fields in [
        "Host: ",
        "Host:x\r\nHost:y",
        "Host:x\r\nX : y",
        "Host:x\r\n bad",
        "Host:x\r\nX: a\0b",
        "Host:x\r\nNoColon",
        "Host:x\r\n: value",
    ] {
        s.request(format!("GET / HTTP/1.1\r\n{fields}\r\n\r\n"), 400);
    }
}

pub fn routing() {
    check("decode once, ignore query, preserve literal + and arbitrary bytes");
    let s = Server::new(&[]);
    for (path, body) in [
        ("/echo/hi%20there?q=%xx", b"hi there".as_slice()),
        ("/echo/", "".as_bytes()),
        ("/echo%2f%252F", b"%2F"),
        ("/echo/a+b/%ff", b"a+b/\xff"),
    ] {
        let r = s.get(path, 200);
        assert_eq!(r.field("Content-Type"), "text/plain");
        r.body(body);
    }
    s.get("/?x=1", 200);
    s.get("/Echo/hi", 404);
    for path in ["/echo/%", "/echo/%a", "/echo/%0g", "/echo/%00"] {
        s.get(path, 400);
    }
}

struct ShortWriter(Vec<u8>);
impl Write for ShortWriter {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let n = b.len().min(2);
        self.0.extend_from_slice(&b[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
pub fn methods() {
    check("write_head on a two-byte writer and an out-of-space slice");
    let mut out = ShortWriter(vec![]);
    write_head(
        &mut out,
        "202 Accepted",
        &[("X-Trace", "x"), ("Content-Length", "0")],
    )
    .unwrap();
    assert_eq!(
        out.0,
        b"HTTP/1.1 202 Accepted\r\nX-Trace: x\r\nContent-Length: 0\r\n\r\n"
    );
    let mut space = [0; 5];
    assert!(
        write_head(&mut space.as_mut_slice(), "200 OK", &[]).is_err(),
        "Return write failures to the caller"
    );
    let s = Server::new(&[]);
    check("HEAD preserves metadata but sends zero body bytes");
    let mut c = s.connect();
    c.send("HEAD /echo/hello HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    let r = c.response(200, true);
    assert_eq!(r.field("Content-Length"), "5");
    assert_eq!(r.field("Content-Type"), "text/plain");
    c.closed();
    check("choose 404, 405 with Allow, or 501");
    let r = s.request(
        "PUT / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        405,
    );
    let mut allowed: Vec<_> = r.field("Allow").split(',').map(str::trim).collect();
    allowed.sort();
    assert_eq!(allowed, ["GET", "HEAD"]);
    s.request(
        "DELETE /missing HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        404,
    );
    s.request(
        "BREW / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        501,
    );
}

pub fn bodies() {
    let s = Server::new(&[]);
    check("read binary bodies across arbitrary boundaries");
    let mut c = s.connect();
    c.send("POST /echo HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Length: 5\r\n\r\na");
    c.silent(SHORT);
    c.send(b"\0\xff\r\n");
    let r = c.read(200);
    assert_eq!(r.field("Content-Type"), "application/octet-stream");
    r.body(b"a\0\xff\r\n");
    c.closed();
    s.request(post("/echo", b""), 200).body("");
    let data = vec![128; 1 << 20];
    s.request(post("/echo", &data), 200).body(data);
    check("reject ambiguous or impossible lengths before waiting for data");
    s.request("POST /echo HTTP/1.1\r\nHost: x\r\n\r\n", 411);
    for (length, code) in [
        ("-1", 400),
        ("+2", 400),
        ("", 400),
        ("1a", 400),
        ("1\r\nContent-Length: 1", 400),
        ("1048577", 413),
        ("99999999999999999999999999", 413),
    ] {
        let mut c = s.connect();
        c.send(format!(
            "POST /echo HTTP/1.1\r\nHost: x\r\nContent-Length: {length}\r\n\r\n"
        ));
        c.read(code);
        c.closed();
    }
    s.request(
        "POST /echo HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nContent-Length: 0\r\n\r\n",
        400,
    );
    s.request(
        "POST /echo HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: gzip\r\n\r\n",
        501,
    );
    check("abandon an incomplete body without claiming success");
    let mut c = s.connect();
    c.send("POST /echo HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\n\r\nab");
    c.eof();
    c.closed();
    s.get("/", 200);
}
