use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

pub fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dq-ingest-devdocs/tests/fixtures")
}

pub fn demo_dir() -> PathBuf {
    fixtures().join("demo")
}

#[derive(Debug, Clone)]
pub struct Request {
    pub path: String,
    pub user_agent: String,
}

pub struct DevDocsServer {
    pub url: String,
    pub requests: Arc<Mutex<Vec<Request>>>,
}

impl DevDocsServer {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let log = requests.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = log.clone();
                thread::spawn(move || handle(stream, &log));
            }
        });
        Self { url, requests }
    }

    pub fn paths(&self) -> Vec<String> {
        self.requests.lock().unwrap().iter().map(|r| r.path.clone()).collect()
    }
}

fn handle(mut stream: TcpStream, log: &Mutex<Vec<Request>>) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let path = line.split_whitespace().nth(1).unwrap_or("/").to_string();
    let mut user_agent = String::new();
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).unwrap_or(0) == 0 || h == "\r\n" {
            break;
        }
        if let Some(v) = h.to_ascii_lowercase().strip_prefix("user-agent:") {
            user_agent = v.trim().to_string();
        }
    }
    log.lock().unwrap().push(Request { path: path.clone(), user_agent });

    let bare = path.split('?').next().unwrap_or(&path);
    let response = if bare == "/docs.json" {
        "HTTP/1.1 302 Found\r\nLocation: /assets/docs-abc.json\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".as_bytes().to_vec()
    } else {
        let file = match bare {
            "/assets/docs-abc.json" => Some(fixtures().join("docs.json")),
            p if p.starts_with("/models/") => {
                let body = format!("fake model file {p}").into_bytes();
                let mut r =
                    format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())
                        .into_bytes();
                r.extend(body);
                let _ = stream.write_all(&r);
                return;
            }
            p if p.starts_with("/llms/") => Some(fixtures().join(&p[1..])),
            p if p.ends_with("/index.json") => Some(demo_dir().join("index.json")),
            p if p.ends_with("/db.json") => Some(demo_dir().join("db.json")),
            _ => None,
        };
        match file.and_then(|f| std::fs::read(f).ok()) {
            Some(body) => {
                let mut r = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .into_bytes();
                r.extend(body);
                r
            }
            None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
        }
    };
    let _ = stream.write_all(&response);
}

pub struct FakeEmbedder;

impl FakeEmbedder {
    const SYNONYMS: [(&'static str, &'static str); 3] =
        [("erase", "removes"), ("final", "last"), ("item", "element")];
    const DIM: usize = 64;

    fn word(w: &str) -> String {
        let w = w.to_lowercase();
        Self::SYNONYMS.iter().find(|(a, _)| *a == w).map_or(w, |(_, b)| b.to_string())
    }
}

impl dq_embed::Embedder for FakeEmbedder {
    fn id(&self) -> &str {
        "fake"
    }

    fn embed(&self, texts: &[String]) -> anyhow::Result<Vec<Vec<f32>>> {
        Ok(texts
            .iter()
            .map(|t| {
                let mut v = vec![0f32; Self::DIM];
                for w in t.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2) {
                    let h =
                        Self::word(w).bytes().fold(7u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64));
                    v[(h % Self::DIM as u64) as usize] += 1.0;
                }
                let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
                v.iter().map(|x| x / n).collect()
            })
            .collect())
    }
}
