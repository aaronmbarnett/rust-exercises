use crate::wire::*;
use http_server::{Full, ThreadPool};
use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

pub fn idle() {
    check("validate timeouts");
    for v in ["0", "-1", "1.5", "4294967296"] {
        Server::invalid(&["--idle-timeout", v]);
    }
    check("close quiet connections and unfinished requests at the configured deadline");
    let s = Server::new(&["--idle-timeout", "1"]);
    for partial in [
        "",
        "GET / HTTP/1.1\r\n",
        "POST /echo HTTP/1.1\r\nHost: x\r\nContent-Length: 2\r\n\r\nx",
    ] {
        let mut c = s.connect();
        let start = Instant::now();
        c.send(partial);
        c.closed();
        let elapsed = start.elapsed();
        assert!(
            (Duration::from_millis(700)..Duration::from_millis(2400)).contains(&elapsed),
            "Expected approximately 1s of inactivity, got {elapsed:?}"
        );
    }
    check("a progressing request can take longer than the idle interval");
    let mut c = s.connect();
    for part in ["GET / HTTP/1.1\r\n", "Host: x\r\n", "Connection: close\r\n"] {
        c.send(part);
        c.silent(Duration::from_millis(400));
    }
    c.send("\r\n");
    c.read(200);
    c.closed();
    check("recover from abandoned clients");
    for _ in 0..5 {
        s.connect().send("GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    }
    s.get("/", 200);
}

pub fn concurrent() {
    let s = Server::new(&[]);
    check("one slow sender cannot stall other clients");
    let mut slow = s.connect();
    slow.send("GET /echo/slow HTTP/1.1\r\n");
    slow.silent(SHORT);
    for i in 0..3 {
        let word = format!("fast-{i}");
        s.get(&format!("/echo/{word}"), 200).body(word);
    }
    slow.send("Host: x\r\nConnection: close\r\n\r\n");
    slow.read(200).body("slow");
    slow.closed();
    check("overlapping clients have independent buffers");
    let mut clients = Vec::new();
    for i in 0..4 {
        let mut c = s.connect();
        c.send(format!("GET /echo/{i}"));
        clients.push(c);
    }
    for c in clients.iter_mut().rev() {
        c.send(" HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    }
    for (i, c) in clients.iter_mut().enumerate() {
        c.read(200).body(i.to_string());
    }
}

pub fn bounded() {
    check("two independent jobs can start, one job waits and the fourth is rejected");
    {
        let pool = ThreadPool::new(2, 1);
        let (tx, rx) = mpsc::channel();
        let mut gates: Vec<mpsc::Sender<()>> = Vec::new();
        let mut ids = Vec::new();
        for _ in 0..2 {
            let (release, hold) = mpsc::channel();
            gates.push(release);
            let sender = tx.clone();
            pool.try_execute(move || {
                sender.send(thread::current().id()).unwrap();
                let _ = hold.recv_timeout(WAIT);
            })
            .expect("Space was available for a worker");
            ids.push(
                rx.recv_timeout(WAIT)
                    .expect("A worker did not start. Release the queue lock before calling a job."),
            );
        }
        assert_ne!(ids[0], ids[1], "Both busy workers must be independent");
        let (report, results) = mpsc::channel();
        let queued = report.clone();
        pool.try_execute(move || queued.send(("queued", thread::current().id())).unwrap())
            .expect("One queue slot should remain");
        let start = Instant::now();
        assert_eq!(
            pool.try_execute(move || report.send(("rejected", thread::current().id())).unwrap()),
            Err(Full)
        );
        assert!(
            start.elapsed() < Duration::from_secs(1),
            "A full queue must not block submission"
        );
        assert!(
            matches!(
                results.recv_timeout(SHORT),
                Err(mpsc::RecvTimeoutError::Timeout)
            ),
            "A queued job ran before a worker was free"
        );
        drop(gates);
        let (job, id) = results.recv_timeout(WAIT).expect("Queued job lost");
        assert_eq!(job, "queued", "The rejected job displaced the waiting job");
        assert!(ids.contains(&id), "Reuse a worker for the queued job");
        assert!(
            results.recv_timeout(SHORT).is_err(),
            "Rejected job ran anyway"
        );
    }

    check("the server limits active connections and sheds excess load");
    let s = Server::new(&[]);
    let mut held = vec![];
    for _ in 0..4 {
        let mut c = s.connect();
        c.send("GET / HTTP/1.1\r\n");
        c.silent(SHORT);
        held.push(c);
    }
    for _ in 0..8 {
        let mut c = s.connect();
        c.send(get("/"));
        held.push(c);
    }
    let mut excess = s.connect();
    let start = Instant::now();
    excess.closed();
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "An overloaded server should reject immediately"
    );
    for c in held.iter_mut().take(4) {
        c.send("Host: x\r\nConnection: close\r\n\r\n");
    }
    for c in &mut held {
        c.read(200);
        c.closed();
    }
    s.get("/", 200);
}

pub fn drain() {
    check("dropping the pool waits for a running job and the queued job");
    let (rx, unblock) = {
        let pool = ThreadPool::new(1, 2);
        let (tx, rx) = mpsc::channel();
        let (release, hold) = mpsc::channel();
        let started = tx.clone();
        pool.try_execute(move || {
            started.send(1).unwrap();
            hold.recv_timeout(WAIT).unwrap();
        })
        .unwrap();
        assert_eq!(rx.recv_timeout(WAIT), Ok(1));
        pool.try_execute(move || tx.send(2).unwrap()).unwrap();
        let unblock = thread::spawn(move || {
            thread::sleep(SHORT);
            release.send(()).unwrap();
        });
        (rx, unblock)
    }; // The pool goes out of scope here.
    assert_eq!(rx.try_recv(), Ok(2), "Drop returned before work finished");
    unblock.join().unwrap();

    check("validate the stop condition and count empty connections");
    Server::invalid(&["--max-connections", "0"]);
    Server::invalid(&["--max-connections", "bad"]);
    let s = Server::new(&["--max-connections", "3"]);
    let mut empty = s.connect();
    empty.eof();
    empty.closed();
    let mut slow = s.connect();
    slow.send("GET /echo/finish HTTP/1.1\r\nHost: x\r\n");
    slow.silent(SHORT);
    s.get("/", 200);
    slow.silent(SHORT);
    slow.send("Connection: close\r\n\r\n");
    slow.read(200).body("finish");
    slow.closed();
    assert!(
        s.wait().success(),
        "Exit cleanly after draining the accepted clients"
    );
}
