// This test target has its own entry point so it can run one whole stage
// (including direct calls into the student's library) in a separate process.
mod basics;
mod storage;
mod wire;
mod workers;

use std::{env, process, thread, time::Duration};
fn main() {
    let Some(arg) = env::args().nth(1) else {
        println!("Run cargo course test to check your server.");
        return;
    };
    let n: usize = arg.parse().expect("Use cargo course test N");
    if env::args().any(|s| s == "-v") {
        wire::VERBOSE.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // A faulty library method (e.g. Drop joining a blocked worker) must
    // not leave the command stuck. Socket and child waits have shorter limits.
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(30));
        eprintln!("Stage {n} timed out. Check for a blocked read, write or worker.");
        wire::timeout_cleanup();
        process::exit(1);
    });
    std::panic::set_hook(Box::new(|info| {
        eprintln!("\nCheck failed · {}", info);
        wire::recent();
    }));
    match n {
        1 => basics::listen(),
        2 => basics::response(),
        3 => basics::framing(),
        4 => basics::request_line(),
        5 => basics::headers(),
        6 => basics::routing(),
        7 => basics::methods(),
        8 => basics::bodies(),
        9 => storage::downloads(),
        10 => storage::uploads(),
        11 => storage::persistent(),
        12 => storage::chunks(),
        13 => storage::ranges(),
        14 => workers::idle(),
        15 => workers::concurrent(),
        16 => workers::bounded(),
        17 => workers::drain(),
        _ => panic!("Unknown stage {n}"),
    }
    println!("  ✓ Stage {n}");
}
