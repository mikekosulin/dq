use std::io::Write;
use std::process::{Command, Stdio};

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn osc52(text: &str) -> String {
    format!("\x1b]52;c;{}\x07", base64(text.as_bytes()))
}

fn pipe(cmd: &str, args: &[&str], text: &str) -> bool {
    let Ok(mut child) = Command::new(cmd)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let wrote = child.stdin.take().is_some_and(|mut s| s.write_all(text.as_bytes()).is_ok());
    wrote && child.wait().is_ok_and(|s| s.success())
}

pub fn copy(text: &str) -> anyhow::Result<()> {
    let native = if cfg!(target_os = "macos") {
        pipe("pbcopy", &[], text)
    } else if cfg!(windows) {
        pipe("clip", &[], text)
    } else {
        (std::env::var_os("WAYLAND_DISPLAY").is_some() && pipe("wl-copy", &[], text))
            || pipe("xclip", &["-selection", "clipboard"], text)
            || pipe("xsel", &["--clipboard", "--input"], text)
    };
    if !native || std::env::var_os("SSH_TTY").is_some() {
        let mut out = std::io::stdout();
        let _ = out.write_all(osc52(text).as_bytes());
        let _ = out.flush();
    }
    Ok(())
}

pub fn open(url: &str) -> anyhow::Result<()> {
    let ok = if cfg!(target_os = "macos") {
        Command::new("open").arg(url).status().is_ok_and(|s| s.success())
    } else if cfg!(windows) {
        Command::new("cmd").args(["/C", "start", "", url]).status().is_ok_and(|s| s.success())
    } else {
        Command::new("xdg-open")
            .arg(url)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    };
    anyhow::ensure!(ok, "could not open a browser");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osc52_wraps_base64() {
        assert_eq!(base64(b"hello"), "aGVsbG8=");
        assert_eq!(base64(b"hi!"), "aGkh");
        assert_eq!(base64(b"a"), "YQ==");
        assert_eq!(osc52("hi!"), "\x1b]52;c;aGkh\x07");
    }
}
