//! Small interfaces for three Rust checkpoints. Leave later stubs alone until
//! you reach them. Add your own functions, modules and unit tests freely.

use std::io::{self, Write};

// Stage 4. The input is the request line without its terminating CRLF.
#[derive(Debug)]
pub struct RequestLine<'a> {
    pub method: &'a str,
    pub target: &'a str,
    pub version: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    Malformed,
    UnsupportedVersion,
}

pub fn parse_request_line(_line: &[u8]) -> Result<RequestLine<'_>, ParseError> {
    todo!("Stage 4: parse a request line")
}

// Stage 7. The caller supplies the status (e.g. "200 OK") and all fields,
// including Content-Length. Write only the head, including the blank line.
pub fn write_head<W: Write>(
    _out: &mut W,
    _status: &str,
    _fields: &[(&str, &str)],
) -> io::Result<()> {
    todo!("Stage 7: write a response head")
}

// Stages 16 and 17. Add private fields as needed.
pub struct ThreadPool;

#[derive(Debug, PartialEq, Eq)]
pub struct Full;

impl ThreadPool {
    /// Both limits are positive. Queue capacity excludes running jobs.
    pub fn new(_workers: usize, _capacity: usize) -> Self {
        todo!("Stage 16: start workers")
    }

    /// Return Err(Full) immediately if the queue cannot take the job.
    pub fn try_execute<F>(&self, _job: F) -> Result<(), Full>
    where
        F: FnOnce() + Send + 'static,
    {
        todo!("Stage 16: submit a job")
    }
}
