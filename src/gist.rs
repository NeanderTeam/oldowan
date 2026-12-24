use anyhow::{Context, Result, bail};
use reqwest::blocking::Client;
use serde::Deserialize;
use std::{collections::BTreeMap, io::Read, time::Duration};

const MAX_RESPONSE: u64 = 8 * 1024 * 1024;

pub struct Gists {
    client: Client,
    base: String,
}

#[derive(Deserialize)]
struct Response {
    id: String,
    public: bool,
    files: BTreeMap<String, File>,
    history: Vec<Revision>,
}
#[derive(Deserialize)]
struct Revision {
    version: String,
}
#[derive(Deserialize)]
struct File {
    content: Option<String>,
    #[serde(default)]
    truncated: bool,
}

pub struct Download {
    pub revision: String,
    pub bytes: Vec<u8>,
}

pub fn validate_id(id: &str) -> Result<()> {
    if id.is_empty() || id.len() > 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("expected hexadecimal Gist ID (not a URL)");
    }
    Ok(())
}
pub fn validate_revision(revision: &str) -> Result<()> {
    if revision.len() != 40 || !revision.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("expected full 40-character revision SHA");
    }
    Ok(())
}

impl Gists {
    pub fn new() -> Result<Self> {
        Self::with_base("https://api.github.com")
    }
    fn with_base(base: &str) -> Result<Self> {
        Ok(Self {
            client: Client::builder()
                .user_agent(concat!("oldowan/", env!("CARGO_PKG_VERSION")))
                .connect_timeout(Duration::from_secs(10))
                .timeout(Duration::from_secs(30))
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
            base: base.to_owned(),
        })
    }

    fn get(&self, id: &str, revision: Option<&str>) -> Result<Response> {
        let suffix = revision.map(|s| format!("/{s}")).unwrap_or_default();
        let response = self
            .client
            .get(format!("{}/gists/{id}{suffix}", self.base))
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send()
            .context("could not fetch Gist")?;
        match response.status().as_u16() {
            200 => {}
            404 => bail!("Gist or revision not found (404)"),
            403 | 429 => bail!("GitHub denied the request or rate limit reached; retry later"),
            status => bail!("GitHub returned HTTP {status}"),
        }
        let mut bytes = Vec::new();
        response.take(MAX_RESPONSE + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_RESPONSE {
            bail!("Gist response exceeds 8 MiB limit");
        }
        let result: Response =
            serde_json::from_slice(&bytes).context("invalid Gist API response")?;
        if !result.id.eq_ignore_ascii_case(id) || !result.public {
            bail!("response must identify the requested public Gist");
        }
        Ok(result)
    }

    pub fn download(&self, id: &str, file: &str, revision: Option<&str>) -> Result<Download> {
        validate_id(id)?;
        crate::config::validate_name(file)?;
        let revision = if let Some(revision) = revision {
            validate_revision(revision)?;
            revision.to_lowercase()
        } else {
            self.get(id, None)?
                .history
                .first()
                .context("Gist has no revision history")?
                .version
                .clone()
        };
        validate_revision(&revision)?;
        // Resolve HEAD first, then fetch immutable content, never cache moving HEAD.
        let response = self.get(id, Some(&revision))?;
        if !response
            .history
            .first()
            .is_some_and(|h| h.version.eq_ignore_ascii_case(&revision))
        {
            bail!("Gist response revision does not match requested revision");
        }
        let selected = response
            .files
            .get(file)
            .context("selected file not found in this Gist revision")?;
        if selected.truncated {
            bail!(
                "selected file is truncated; files exceeding the API content limit are not supported"
            );
        }
        let bytes = selected
            .content
            .as_ref()
            .context("Gist file has no text content")?
            .as_bytes()
            .to_vec();
        Ok(Download { revision, bytes })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
    };
    const REV: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn serve(responses: Vec<(String, u16, String)>) -> (Gists, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            for (path, status, body) in responses {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                assert_eq!(line, format!("GET {path} HTTP/1.1\r\n"));
                loop {
                    line.clear();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" {
                        break;
                    }
                }
                write!(stream, "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            }
        });
        (Gists::with_base(&base).unwrap(), handle)
    }
    fn body(truncated: bool) -> String {
        serde_json::json!({"id":"abc123", "public":true, "history":[{"version":REV}], "files":{"tool.py":{"content":"print('hello')\n", "truncated":truncated}}}).to_string()
    }
    #[test]
    fn resolves_head_then_downloads_pinned_revision() {
        let (client, server) = serve(vec![
            ("/gists/abc123".into(), 200, body(false)),
            (format!("/gists/abc123/{REV}"), 200, body(false)),
        ]);
        let result = client.download("abc123", "tool.py", None).unwrap();
        assert_eq!(result.revision, REV);
        assert_eq!(result.bytes, b"print('hello')\n");
        server.join().unwrap();
    }
    #[test]
    fn sync_restores_pinned_content_without_changing_manifest_or_accepting_new_hash() {
        use crate::{
            config::{Paths, Tool},
            remote,
        };
        let home = tempfile::tempdir().unwrap();
        let paths = Paths {
            config: home.path().join("config"),
            cache: home.path().join("cache"),
        };
        let mut tool = Tool {
            source: None,
            gist: Some("abc123".into()),
            revision: Some(REV.into()),
            file: "tool.py".into(),
            runtime: "python3".into(),
            description: String::new(),
            sha256: crate::hash(b"print('hello')\n"),
        };
        let (client, server) = serve(vec![(format!("/gists/abc123/{REV}"), 200, body(false))]);
        remote::sync(&paths, "demo", &tool, &client).unwrap();
        server.join().unwrap();
        assert_eq!(
            std::fs::read(remote::cache_path(&paths, "demo", &tool)).unwrap(),
            b"print('hello')\n"
        );
        // Cached sync makes no network request, even with the server stopped.
        remote::sync(&paths, "demo", &tool, &client).unwrap();
        std::fs::remove_file(remote::cache_path(&paths, "demo", &tool)).unwrap();
        tool.sha256 = crate::hash(b"different trusted content");
        let (client, server) = serve(vec![(format!("/gists/abc123/{REV}"), 200, body(false))]);
        assert!(remote::sync(&paths, "demo", &tool, &client).is_err());
        server.join().unwrap();
        assert!(!remote::cache_path(&paths, "demo", &tool).exists());
    }

    #[test]
    fn rejects_missing_truncated_mismatched_private_and_http_errors() {
        for (status, body, file) in [
            (404, "{}".into(), "tool.py"),
            (403, "{}".into(), "tool.py"),
            (429, "{}".into(), "tool.py"),
            (200, "bad json".into(), "tool.py"),
            (200, body(true), "tool.py"),
            (200, body(false), "missing.py"),
            (200, body(false).replace(REV, &"b".repeat(40)), "tool.py"),
            (200, body(false).replace("true", "false"), "tool.py"),
        ] {
            let (client, server) = serve(vec![(format!("/gists/abc123/{REV}"), status, body)]);
            assert!(client.download("abc123", file, Some(REV)).is_err());
            server.join().unwrap();
        }
    }
}
