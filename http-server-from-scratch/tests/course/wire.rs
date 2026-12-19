// Loopback test client. All network operations have deadlines. Buffering
// belongs to the connection, so pipelined responses keep their unread bytes.
use std::{
    collections::VecDeque,
    env, fs,
    io::{self, BufRead, BufReader, Read, Write},
    net::{Shutdown, SocketAddr, TcpStream},
    path::PathBuf,
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
pub const WAIT: Duration = Duration::from_secs(3);
pub const SHORT: Duration = Duration::from_millis(120);
pub static VERBOSE: AtomicBool = AtomicBool::new(false);
static LOG: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
static ACTIVE: Mutex<Option<Child>> = Mutex::new(None);
static FIXTURES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

pub fn check(name: &str) {
    println!("  · {name}");
    LOG.lock().unwrap().clear();
}
fn trace(message: String) {
    if VERBOSE.load(Ordering::Relaxed) {
        eprintln!("    {message}");
    }
    let mut log = LOG.lock().unwrap();
    if log.len() >= 8 {
        log.pop_front();
    }
    log.push_back(message);
}
fn preview(bytes: &[u8]) -> String {
    let prefix: String = bytes
        .iter()
        .take(240)
        .flat_map(|b| std::ascii::escape_default(*b))
        .map(char::from)
        .collect();
    if bytes.len() > 240 {
        format!("{prefix}… ({} bytes)", bytes.len())
    } else {
        prefix
    }
}
pub fn recent() {
    if !VERBOSE.load(Ordering::Relaxed) {
        if let Ok(log) = LOG.try_lock() {
            for line in log.iter() {
                eprintln!("    {line}");
            }
        }
    }
}
pub fn stop_active() {
    if let Some(mut child) = ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

pub fn timeout_cleanup() {
    stop_active();
    // process::exit on the watchdog thread bypasses Fixture::drop.
    for path in FIXTURES.lock().unwrap().drain(..) {
        let _ = fs::remove_dir_all(path);
    }
}

pub struct Fixture(pub PathBuf);
impl Fixture {
    pub fn new() -> Self {
        let dir = env::temp_dir().join(format!(
            "http-course-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        FIXTURES.lock().unwrap().push(dir.clone());
        Self(dir)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
        FIXTURES.lock().unwrap().retain(|path| path != &self.0);
    }
}

pub struct Server {
    address: SocketAddr,
    _work: Fixture,
    diagnostic: mpsc::Receiver<()>,
    extra_stdout: mpsc::Receiver<String>,
}
impl Drop for Server {
    fn drop(&mut self) {
        stop_active();
        if !thread::panicking() {
            if let Ok(bytes) = self.extra_stdout.recv_timeout(SHORT) {
                panic!(
                    "Unexpected stdout after readiness ({bytes}). Send diagnostics to stderr with eprintln!."
                );
            }
        }
    }
}
impl Server {
    pub fn port(&self) -> u16 {
        self.address.port()
    }
    fn launch(args: &[&str]) -> (Self, mpsc::Receiver<String>) {
        let work = Fixture::new();
        trace(format!("$ server {}", args.join(" ")));
        let mut child = Command::new(env!("CARGO_BIN_EXE_server"))
            .current_dir(&work.0)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("Could not start the server");
        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        let mut guard = ACTIVE.lock().unwrap();
        assert!(
            guard.is_none(),
            "The tester may only own one server at a time"
        );
        *guard = Some(child);
        drop(guard);
        let (tx, rx) = mpsc::channel();
        let (extra, extra_stdout) = mpsc::channel();
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut buf = String::new();
            if (&mut reader).take(256).read_line(&mut buf).is_ok() && !buf.is_empty() {
                let _ = tx.send(buf);
            }
            drop(tx);
            // Keep draining the pipe so stray println! calls cannot block
            // the student server or turn into misleading broken-pipe errors.
            if let Ok(bytes) = reader.fill_buf() {
                if !bytes.is_empty() {
                    let _ = extra.send(preview(bytes));
                    let _ = io::copy(&mut reader, &mut io::sink());
                }
            }
        });
        let (sent, diagnostic) = mpsc::sync_channel(1);
        thread::spawn(move || {
            let mut reader = BufReader::new(stderr);
            // Bound each log entry even for a student printing a whole file.
            loop {
                let mut line = vec![];
                match (&mut reader).take(4096).read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    _ => {
                        trace(format!("stderr · {}", preview(&line)));
                        if line.iter().any(|b| !b.is_ascii_whitespace()) {
                            let _ = sent.try_send(());
                        }
                    }
                }
            }
        });
        (
            Self {
                address: "127.0.0.1:0".parse().unwrap(),
                _work: work,
                diagnostic,
                extra_stdout,
            },
            rx,
        )
    }
    pub fn new(args: &[&str]) -> Self {
        let mut options = vec!["--port", "0"];
        options.extend_from_slice(args);
        Self::on(&options)
    }
    pub fn on(args: &[&str]) -> Self {
        let (mut s, rx) = Self::launch(args);
        let line = rx.recv_timeout(WAIT).unwrap_or_else(|_| {
            let _ = s.diagnostic.recv_timeout(SHORT);
            panic!("Expected a flushed LISTENING 127.0.0.1:<actual port> line. Implement the listener in src/main.rs (stages/01.md)");
        });
        assert!(
            line.ends_with('\n'),
            "End the readiness line with a newline"
        );
        trace(format!("stdout · {}", line.trim_end()));
        s.address = line
            .trim_end()
            .strip_prefix("LISTENING ")
            .and_then(|text| text.parse().ok())
            .expect("Print LISTENING 127.0.0.1:<actual port>");
        assert!(
            s.address.ip() == std::net::Ipv4Addr::LOCALHOST && s.address.port() != 0,
            "Report the actual loopback address from local_addr()"
        );
        if let Some(port) = args
            .windows(2)
            .find(|a| a[0] == "--port")
            .map(|a| a[1])
            .filter(|p| *p != "0")
        {
            assert_eq!(s.address.port().to_string(), port);
        }
        s
    }
    pub fn invalid(args: &[&str]) {
        let (s, _) = Self::launch(args);
        let status = s.wait();
        s.diagnostic
            .recv_timeout(WAIT)
            .expect("Explain startup failures on stderr");
        assert!(
            status.code().is_some_and(|n| n != 0),
            "Invalid arguments {args:?} must exit with an error, without panicking"
        );
        assert_ne!(
            status.code(),
            Some(101),
            "Return an error instead of panicking"
        );
    }
    pub fn wait(&self) -> ExitStatus {
        let start = Instant::now();
        loop {
            let status = ACTIVE.lock().unwrap().as_mut().unwrap().try_wait().unwrap();
            if let Some(s) = status {
                return s;
            }
            assert!(
                start.elapsed() < WAIT,
                "Server did not exit within {WAIT:?}"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }
    pub fn connect(&self) -> Client {
        let stream = TcpStream::connect_timeout(&self.address, WAIT)
            .expect("Could not connect to the advertised address");
        stream.set_read_timeout(Some(WAIT)).unwrap();
        stream.set_write_timeout(Some(WAIT)).unwrap();
        Client(BufReader::new(stream))
    }
    pub fn request(&self, raw: impl AsRef<[u8]>, code: u16) -> Response {
        let mut c = self.connect();
        let raw = raw.as_ref();
        c.send(raw);
        // This helper sends only terminal requests. Persistent tests use
        // Client directly so they can look for the next response.
        let response = c.response(code, raw.starts_with(b"HEAD "));
        c.closed();
        response
    }
    pub fn get(&self, path: &str, code: u16) -> Response {
        self.request(get(path), code)
    }
}
pub fn get(path: &str) -> String {
    format!("GET {path} HTTP/1.1\r\nHost: local\r\nConnection: close\r\n\r\n")
}
pub fn post(path: &str, data: &[u8]) -> Vec<u8> {
    let mut bytes = format!(
        "POST {path} HTTP/1.1\r\nHost: local\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
        data.len()
    )
    .into_bytes();
    bytes.extend_from_slice(data);
    bytes
}

pub struct Client(BufReader<TcpStream>);
impl Client {
    pub fn send(&mut self, bytes: impl AsRef<[u8]>) {
        trace(format!("→ {}", preview(bytes.as_ref())));
        self.0
            .get_mut()
            .write_all(bytes.as_ref())
            .expect("Writing the request failed");
    }
    pub fn eof(&self) {
        self.0.get_ref().shutdown(Shutdown::Write).unwrap();
    }
    pub fn silent(&mut self, wait: Duration) {
        self.0.get_ref().set_read_timeout(Some(wait)).unwrap();
        let result = self.0.read(&mut [0]);
        self.0.get_ref().set_read_timeout(Some(WAIT)).unwrap();
        assert!(
            matches!(result,Err(ref e) if matches!(e.kind(),io::ErrorKind::TimedOut|io::ErrorKind::WouldBlock)),
            "Expected an open, quiet connection for {wait:?}, read returned {result:?}"
        );
    }
    pub fn closed(&mut self) {
        match self.0.read(&mut [0]) {
            Ok(0) => (),
            Err(e) if e.kind() == io::ErrorKind::ConnectionReset => (),
            other => {
                panic!("Expected connection close with no more bytes, read returned {other:?}")
            }
        }
    }
    fn line(&mut self) -> String {
        let mut line = Vec::new();
        (&mut self.0).take(16384).read_until(b'\n',&mut line).expect("Waiting for a response line. Check that your server writes and flushes a complete response");
        trace(format!("← {}", preview(&line)));
        let bytes = line
            .strip_suffix(b"\r\n")
            .expect("Expected a response line ending in CRLF. Did the connection close early?");
        String::from_utf8_lossy(bytes).into_owned()
    }
    pub fn read(&mut self, code: u16) -> Response {
        self.response(code, false)
    }
    pub fn response(&mut self, code: u16, head: bool) -> Response {
        let status = self.line();
        assert!(
            status.starts_with(&format!("HTTP/1.1 {code} ")),
            "Expected HTTP/1.1 {code}, got {status:?}"
        );
        let mut fields = Vec::new();
        loop {
            let line = self.line();
            if line.is_empty() {
                break;
            }
            let (name, value) = line.split_once(':').expect("Expected Name: value");
            assert!(fields.len() < 256, "Too many response headers");
            fields.push((name.to_ascii_lowercase(), value.trim().to_owned()));
        }
        let mut r = Response {
            fields,
            body: vec![],
        };
        let len = r.field("Content-Length");
        assert!(
            !len.is_empty() && len.bytes().all(|b| b.is_ascii_digit()),
            "Expected decimal Content-Length"
        );
        let n: usize = len.parse().expect("Invalid response length");
        assert!(
            n <= 8 * 1024 * 1024,
            "Unexpected response length {n} in this test"
        );
        if !head {
            r.body.resize(n, 0);
            self.0
                .read_exact(&mut r.body)
                .expect("Could not read Content-Length bytes");
            trace(format!("← body {}", preview(&r.body)));
            if code >= 400 {
                r.body(b"");
            }
        }
        r
    }
}
pub struct Response {
    fields: Vec<(String, String)>,
    body: Vec<u8>,
}
impl Response {
    pub fn field(&self, name: &str) -> &str {
        let mut hits = self
            .fields
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case(name));
        let value = &hits
            .next()
            .unwrap_or_else(|| panic!("Missing {name} header"))
            .1;
        assert!(hits.next().is_none(), "Repeated {name} header");
        value
    }
    pub fn body(&self, expected: impl AsRef<[u8]>) {
        let b = expected.as_ref();
        assert!(
            self.body == b,
            "Body mismatch. Expected {:?}, got {:?}",
            preview(b),
            preview(&self.body)
        );
    }
}
