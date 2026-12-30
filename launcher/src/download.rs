use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::slice;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::catalog::{Asset, Catalog, is_newer};
use crate::files;

/// How long broken connections are tried again while nothing arrives.
const PATIENCE: Duration = Duration::from_secs(30);
/// The same for the other mirror once one has answered.
const SHORT_PATIENCE: Duration = Duration::from_secs(4);
const PAUSE: Duration = Duration::from_millis(300);
const DAMAGED: &str = "error.checksum";

pub struct Mirror {
    pub page: &'static str,
    files: &'static str,
}

pub const MIRRORS: [Mirror; 2] = [
    Mirror {
        page: "https://github.com/C1yHAX/bbc-continued",
        files: "https://github.com/C1yHAX/bbc-continued/releases/latest/download/",
    },
    Mirror {
        page: "https://gitlab.com/c0d1ngf1eber/bbc-continued",
        files: "https://gitlab.com/c0d1ngf1eber/bbc-continued/-/releases/permalink/latest/downloads/",
    },
];

enum Stop {
    /// The connection broke off, so another try can help.
    Broken,
    /// The server does not give out the file, or there is no network.
    Refused,
    Local(String),
}

fn request(url: &str, from: u64) -> Result<ureq::Response, Stop> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(15))
        .user_agent(concat!("bbc-continued/", env!("CARGO_PKG_VERSION")))
        .build();
    let mut request = agent.get(url);
    if from > 0 {
        request = request.set("Range", &format!("bytes={from}-"));
    }
    request.call().map_err(|error| match error {
        ureq::Error::Status(code, _) if code < 500 => Stop::Refused,
        ureq::Error::Transport(e) if e.kind() == ureq::ErrorKind::Dns => Stop::Refused,
        _ => Stop::Broken,
    })
}

/// The newest catalog of all mirrors, which are asked at the same time.
pub fn catalog() -> Result<Catalog, String> {
    let answered = AtomicBool::new(false);
    let ask = |mirror: &Mirror| {
        let start = Instant::now();
        loop {
            match request(&format!("{}catalog.json", mirror.files), 0) {
                Ok(response) => {
                    if let Ok(text) = response.into_string() {
                        answered.store(true, Ordering::Relaxed);
                        return serde_json::from_str::<Catalog>(&text).ok();
                    }
                }
                Err(Stop::Broken) => {}
                Err(_) => return None,
            }
            let patience = if answered.load(Ordering::Relaxed) { SHORT_PATIENCE } else { PATIENCE };
            if start.elapsed() > patience {
                return None;
            }
            thread::sleep(PAUSE);
        }
    };
    let ask = &ask;
    let found = thread::scope(|scope| {
        let asked = MIRRORS.each_ref().map(|mirror| scope.spawn(move || ask(mirror)));
        asked.map(|thread| thread.join().ok().flatten())
    });
    let newest = found.into_iter().flatten().reduce(|a, b| if is_newer(&b.version, &a.version) { b } else { a });
    newest.ok_or_else(|| "error.offline".into())
}

/// Loads a file from any mirror and only keeps it if its checksum is right.
pub fn asset(asset: &Asset, target: &Path, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let urls = MIRRORS.each_ref().map(|mirror| format!("{}{}", mirror.files, asset.file));
    let result = load(&urls, asset, target, progress);
    if result.is_err() {
        let _ = fs::remove_file(target);
    }
    result
}

/// Another release can hide behind the same name, so after a wrong checksum each mirror is tried alone.
fn load(urls: &[String], asset: &Asset, target: &Path, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    match load_from(urls, asset, target, progress) {
        Err(error) if error == DAMAGED => {}
        result => return result,
    }
    let mut alone = urls.iter().map(|url| load_from(slice::from_ref(url), asset, target, progress));
    alone.find(Result::is_ok).unwrap_or_else(|| Err(DAMAGED.into()))
}

/// After a break the next mirror goes on where the last one stopped.
fn load_from(urls: &[String], asset: &Asset, target: &Path, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let mut file = File::create(target).map_err(|e| e.to_string())?;
    let (mut done, mut refused, mut last) = (0, 0, Instant::now());
    for url in urls.iter().cycle() {
        let before = done;
        match append(url, &mut file, &mut done, asset.size, progress) {
            Ok(()) if files::sha256(target)?.eq_ignore_ascii_case(&asset.sha256) => return Ok(()),
            Ok(()) => return Err(DAMAGED.into()),
            Err(Stop::Broken) => refused = 0,
            Err(Stop::Refused) => refused += 1,
            Err(Stop::Local(error)) => return Err(error),
        }
        if done != before {
            last = Instant::now();
        }
        if refused == urls.len() || last.elapsed() > PATIENCE {
            break;
        }
        thread::sleep(PAUSE);
    }
    Err("error.offline".into())
}

fn whole_size(response: &ureq::Response) -> Option<u64> {
    let header = if response.status() == 206 { "Content-Range" } else { "Content-Length" };
    response.header(header)?.rsplit('/').next()?.parse().ok()
}

fn append(url: &str, file: &mut File, done: &mut u64, size: u64, progress: &dyn Fn(u64, u64)) -> Result<(), Stop> {
    let local = |e: io::Error| Stop::Local(e.to_string());
    let response = request(url, *done)?;
    if whole_size(&response).is_some_and(|found| found != size) {
        return Err(Stop::Refused);
    }
    if response.status() != 206 {
        *done = 0;
    }
    file.set_len(*done).and_then(|()| file.seek(SeekFrom::Start(*done))).map_err(local)?;
    let mut reader = response.into_reader();
    let mut buffer = vec![0u8; 256 * 1024];
    loop {
        let read = reader.read(&mut buffer).map_err(|_| Stop::Broken)?;
        if read == 0 {
            return Ok(());
        }
        file.write_all(&buffer[..read]).map_err(local)?;
        *done += read as u64;
        progress(*done, size.max(*done));
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use super::*;

    /// Answers one connection after the other and returns what was asked.
    fn server<const N: usize>(answers: [&'static str; N]) -> (Vec<String>, thread::JoinHandle<Vec<String>>) {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", server.local_addr().unwrap());
        let asked = thread::spawn(move || {
            let answer = |text: &str| {
                let (mut stream, _) = server.accept().unwrap();
                let mut buffer = [0; 1024];
                let length = if text.is_empty() { 0 } else { stream.read(&mut buffer).unwrap() };
                stream.write_all(text.as_bytes()).unwrap();
                String::from_utf8_lossy(&buffer[..length]).to_lowercase()
            };
            answers.into_iter().map(answer).collect()
        });
        (vec![format!("{url}one"), format!("{url}two")], asked)
    }

    fn try_load<const N: usize>(answers: [&'static str; N]) -> (Result<String, String>, Vec<String>) {
        let (urls, asked) = server(answers);
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("file");
        fs::write(&target, "bbc mods").unwrap();
        let asset = Asset { version: String::new(), file: String::new(), sha256: files::sha256(&target).unwrap(), size: 8 };
        let result = load(&urls, &asset, &target, &|_, _| {});
        (result.map(|()| fs::read_to_string(&target).unwrap()), asked.join().unwrap())
    }

    #[test]
    fn a_broken_download_goes_on_with_the_next_mirror() {
        let (result, asked) = try_load([
            "",
            "HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nbbc ",
            "HTTP/1.1 206 Partial Content\r\nContent-Length: 4\r\nContent-Range: bytes 4-7/8\r\n\r\nmods",
        ]);
        assert_eq!(result.unwrap(), "bbc mods");
        assert!(asked[1].starts_with("get /two") && !asked[1].contains("range:"));
        assert!(asked[2].starts_with("get /one") && asked[2].contains("range: bytes=4-"), "{}", asked[2]);
    }

    #[test]
    fn a_server_that_starts_again_replaces_the_beginning() {
        let whole = "HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nbbc mods";
        assert_eq!(try_load(["HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nbbc", whole]).0.unwrap(), "bbc mods");
        let wrong = "HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nbbc xxxx";
        assert_eq!(try_load([wrong, whole]).0.unwrap(), "bbc mods");
        assert_eq!(try_load([wrong, wrong, wrong]).0.unwrap_err(), "error.checksum");
    }

    #[test]
    fn another_release_is_not_mixed_in() {
        let start = "HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nbbc ";
        let end = "HTTP/1.1 206 Partial Content\r\nContent-Length: 4\r\nContent-Range: bytes 4-7/8\r\n\r\nmods";
        let longer = "HTTP/1.1 206 Partial Content\r\nContent-Length: 5\r\nContent-Range: bytes 4-8/9\r\n\r\nolder";
        let (result, asked) = try_load(["HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nbbc older", start, longer, end]);
        assert_eq!(result.unwrap(), "bbc mods");
        assert!(asked[3].starts_with("get /two"));
        let same_size = "HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nbbc olds";
        assert_eq!(try_load([same_size, same_size, start, end]).0.unwrap(), "bbc mods");
    }

    #[test]
    fn missing_files_end_the_download_at_once() {
        let start = Instant::now();
        let missing = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n";
        assert_eq!(try_load([missing, missing]).0.unwrap_err(), "error.offline");
        assert!(start.elapsed() < PATIENCE / 2);
    }
}
