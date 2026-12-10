//! The `course` scheme: how the page loads the open course.
//!
//! Every file of the open course has an address, `course://localhost/<path>`.
//! A lesson, a prompt, a snippet, and a component are served as JavaScript
//! modules, built when the course was opened. An image, a sound, or a video
//! is served as itself, in ranges when the page asks for a range, which is
//! how a player seeks. The page loads all of them the way it loads anything:
//! `import()` for a module, `src` for media.

use std::path::Path;

use anneal_core::{FileKind, course_file, kind_of};
use tauri::http::{Request, Response, StatusCode, header};
use tauri::{AppHandle, Manager};

use crate::commands::{AppModules, Open};

const SCRIPT: &str = "text/javascript; charset=utf-8";

pub fn respond(app: &AppHandle, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let path = decode(request.uri().path());
    let path = path.trim_start_matches('/');
    let found = if let Some(module) = path.strip_prefix("@app/") {
        app_module(app, module)
    } else {
        course(app, path, request)
    };
    found.unwrap_or_else(|message| {
        reply(StatusCode::NOT_FOUND, "text/plain; charset=utf-8", message.into_bytes())
    })
}

fn reply(status: StatusCode, content_type: &str, body: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        // A module is imported from the page, which is another origin.
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::CACHE_CONTROL, "no-store")
        .body(body)
        .unwrap_or_default()
}

/// A module the app provides, as a module a course can import by name. The
/// page keeps the real thing, and this hands it on.
fn app_module(app: &AppHandle, module: &str) -> Result<Response<Vec<u8>>, String> {
    let known = app.state::<AppModules>();
    let known = known.0.lock().map_err(|_| "the app modules are not available")?;
    let names = known
        .get(module)
        .ok_or_else(|| format!("`{module}` is not a module the app provides"))?;
    let names: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|name| *name != "default" && is_identifier(name))
        .collect();
    let code = format!(
        "const provided = globalThis.__anneal_modules[{module:?}];\nexport default provided;\nexport const {{ {} }} = provided;\n",
        names.join(", ")
    );
    Ok(reply(StatusCode::OK, SCRIPT, code.into_bytes()))
}

fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn course(app: &AppHandle, path: &str, request: &Request<Vec<u8>>) -> Result<Response<Vec<u8>>, String> {
    let open = app.state::<Open>();
    let open = open.0.lock().map_err(|_| "the open course is not available")?;
    let session = open.as_ref().ok_or("no course is open")?;
    match kind_of(path) {
        Some(FileKind::Mdx | FileKind::Script) => {
            let code = session
                .modules
                .get(path)
                .ok_or_else(|| format!("`{path}` was not built with the course"))?;
            Ok(reply(StatusCode::OK, SCRIPT, code.clone().into_bytes()))
        }
        Some(FileKind::Media(media_type)) => {
            if request.uri().query() == Some("module") {
                // What a script gets when it imports a picture: its address.
                let code = "export default import.meta.url.split(\"?\")[0];\n";
                return Ok(reply(StatusCode::OK, SCRIPT, code.as_bytes().to_vec()));
            }
            media(session.course.root(), path, media_type, request)
        }
        None => Err(format!("`{path}` is not a kind of file a course can show")),
    }
}

fn media(root: &Path, path: &str, media_type: &str, request: &Request<Vec<u8>>) -> Result<Response<Vec<u8>>, String> {
    let bytes = course_file(root, path).map_err(|error| error.to_string())?.bytes;
    let total = bytes.len();
    let range = request
        .headers()
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| byte_range(value, total));
    let Some((start, end)) = range else {
        let mut response = reply(StatusCode::OK, media_type, bytes);
        response.headers_mut().insert(header::ACCEPT_RANGES, "bytes".parse().map_err(|_| "bad header")?);
        return Ok(response);
    };
    let mut response = reply(StatusCode::PARTIAL_CONTENT, media_type, bytes[start..=end].to_vec());
    let headers = response.headers_mut();
    headers.insert(header::ACCEPT_RANGES, "bytes".parse().map_err(|_| "bad header")?);
    headers.insert(
        header::CONTENT_RANGE,
        format!("bytes {start}-{end}/{total}").parse().map_err(|_| "bad header")?,
    );
    Ok(response)
}

/// `bytes=a-b`, `bytes=a-`, or `bytes=-n`, as the first and last byte.
fn byte_range(value: &str, total: usize) -> Option<(usize, usize)> {
    let (first, last) = value.strip_prefix("bytes=")?.split(',').next()?.trim().split_once('-')?;
    if total == 0 {
        return None;
    }
    let (start, end) = match (first.is_empty(), last.is_empty()) {
        (true, false) => (total.saturating_sub(last.parse().ok()?), total - 1),
        (false, true) => (first.parse().ok()?, total - 1),
        (false, false) => (first.parse().ok()?, last.parse::<usize>().ok()?.min(total - 1)),
        (true, true) => return None,
    };
    (start <= end && start < total).then_some((start, end))
}

/// A URL path with its `%XX` escapes turned back into bytes.
fn decode(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escaped = (bytes[at] == b'%')
            .then(|| bytes.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                out.push(byte);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_is_the_first_and_last_byte() {
        assert_eq!(byte_range("bytes=0-9", 100), Some((0, 9)));
        assert_eq!(byte_range("bytes=90-", 100), Some((90, 99)));
        assert_eq!(byte_range("bytes=-10", 100), Some((90, 99)));
        assert_eq!(byte_range("bytes=50-500", 100), Some((50, 99)));
        assert_eq!(byte_range("bytes=100-", 100), None);
        assert_eq!(byte_range("items=0-9", 100), None);
    }

    #[test]
    fn a_path_is_decoded() {
        assert_eq!(decode("/topics/a%20b/Pick.tsx"), "/topics/a b/Pick.tsx");
        assert_eq!(decode("/plain"), "/plain");
        assert_eq!(decode("/odd%"), "/odd%");
    }
}
