//! Utilidades: rodar comandos, trabalho em segundo plano, avisar a barra.

use gtk::{gio, glib};
use std::ffi::OsStr;
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Roda um comando e devolve (código de saída, saída).
/// Desiste (código 1, sem saída) depois de `timeout` segundos.
pub fn run<S: AsRef<OsStr>>(cmd: &[S], timeout: u64) -> (i32, String) {
    let Some((prog, args)) = cmd.split_first() else {
        return (1, String::new());
    };
    let spawned = Command::new(prog)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = spawned else {
        return (1, String::new());
    };

    let mut stdout = child.stdout.take().expect("stdout com pipe");
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    });

    let deadline = Instant::now() + Duration::from_secs(timeout);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let out = reader.join().unwrap_or_default();
                return (status.code().unwrap_or(1), out);
            }
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(15)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return (1, String::new());
            }
        }
    }
}

/// Roda `work` numa thread e entrega o resultado a `done` na thread da interface.
pub fn in_background<T, W, D>(work: W, done: D)
where
    T: Send + 'static,
    W: FnOnce() -> T + Send + 'static,
    D: FnOnce(T) + 'static,
{
    glib::MainContext::default().spawn_local(async move {
        if let Ok(result) = gio::spawn_blocking(work).await {
            done(result);
        }
    });
}

/// Roda `work` numa thread, sem esperar resposta.
pub fn spawn<W: FnOnce() + Send + 'static>(work: W) {
    in_background(work, |_| ());
}

/// Manda a Waybar atualizar um módulo (`"signal": N` na config.jsonc).
pub fn refresh_bar(signal: i32) {
    let signum = libc::SIGRTMIN() + signal;
    let Ok(procs) = std::fs::read_dir("/proc") else {
        return;
    };
    for entry in procs.flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|s| s.parse::<i32>().ok()) else {
            continue;
        };
        if read_sys(format!("/proc/{pid}/comm")).as_deref() == Some("waybar") {
            unsafe { libc::kill(pid, signum) };
        }
    }
}

/// Abre um programa separado do popup (continua aberto quando o popup fecha).
pub fn launch(cmd: &[&str]) {
    let Some((prog, args)) = cmd.split_first() else {
        return;
    };
    let mut command = Command::new(prog);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    unsafe {
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let _ = command.spawn();
}

/// Divide uma linha do `nmcli -t` respeitando os ':' escapados (\:).
pub fn split_terse(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            cur.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == ':' {
            fields.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    fields.push(cur);
    fields
}

/// Lê um arquivo pequeno (sysfs, /proc) sem espaços nas pontas.
pub fn read_sys(path: impl AsRef<Path>) -> Option<String> {
    std::fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

pub fn config_dir() -> PathBuf {
    match std::env::var_os("XDG_CONFIG_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"),
    }
}
