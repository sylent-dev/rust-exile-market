//! The local servers the tests of the network share, and the agent that reaches them.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use super::{Scheme, agent_over};

/// The address of a local server that answers each request with the status line and the
/// headers `head` and with `body`, and the number of requests it got.
pub fn server(head: impl Into<String>, body: Vec<u8>) -> (String, Arc<AtomicUsize>) {
    let (address, requests, _) = recording_server(head, body);
    (address, requests)
}

/// The lines of the requests a local server got, a request each: the request line, then
/// its headers, their names in lowercase.
pub type Heads = Arc<Mutex<Vec<Vec<String>>>>;

/// [`server`], which also keeps the lines of each request.
pub fn recording_server(
    head: impl Into<String>,
    body: Vec<u8>,
) -> (String, Arc<AtomicUsize>, Heads) {
    let head = head.into();
    let listener = TcpListener::bind("127.0.0.1:0").expect("a local port");
    let address = listener.local_addr().expect("its address");
    let requests = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&requests);
    let heads = Heads::default();
    let kept = Arc::clone(&heads);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut request = BufReader::new(stream.try_clone().expect("the same stream"));
            let mut lines = Vec::new();
            let mut line = String::new();
            while request.read_line(&mut line).is_ok_and(|read| read > 2) {
                // The name of a header in lowercase, its value as it was sent.
                let sent = line.trim_end();
                lines.push(match sent.split_once(':') {
                    Some((name, value)) => format!("{}:{value}", name.to_ascii_lowercase()),
                    None => sent.to_owned(),
                });
                line.clear();
            }
            // The body of a `POST`, read whole before the answer.
            let length = header(&lines, "content-length").and_then(|text| text.parse().ok());
            let mut body_sent = vec![0; length.unwrap_or(0)];
            if request.read_exact(&mut body_sent).is_err() {
                continue;
            }
            // Before the count, which the tests wait for.
            kept.lock().expect("the lines").push(lines);
            counted.fetch_add(1, Ordering::SeqCst);
            let head = format!(
                "HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            // The reader may hang up before the end: it refuses a long answer.
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        }
    });
    (format!("http://{address}/"), requests, heads)
}

/// The agent of the application, but for a local server, which doesn't speak HTTPS.
pub fn local_agent() -> ureq::Agent {
    agent_over(Scheme::AlsoHttp)
}

/// The header `name` (in lowercase) of a request kept by [`recording_server`].
pub fn header<'a>(request: &'a [String], name: &str) -> Option<&'a str> {
    request.iter().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        (key == name).then_some(value.trim())
    })
}
