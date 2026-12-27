//! Ícones da barra no estilo do macOS (SVG desenhado aqui mesmo).
//!
//! Uso: waybar-icons battery|wifi
//! Imprime o caminho do SVG para o módulo "image" da Waybar.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BOLT: &str = "M13.1 1.2 L7.4 7.3 H11.0 L10.2 11.8 L16.1 5.6 H12.3 Z";

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    let dir = PathBuf::from(std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into()))
        .join("waybar-icons");
    let _ = fs::create_dir_all(&dir);

    let file = match arg.as_str() {
        "battery" => match battery(&dir) {
            Some(f) => f,
            None => return, // sem bateria: não mostra nada
        },
        "wifi" => wifi(&dir),
        _ => {
            eprintln!("uso: waybar-icons battery|wifi");
            std::process::exit(1);
        }
    };
    println!("{}", file.display());
}

fn read(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

/// Grava o arquivo só se ele ainda não existir (um arquivo por estado).
/// Escreve num temporário e renomeia, para a Waybar nunca ler um SVG pela metade.
fn write_once(file: &Path, svg: impl FnOnce() -> String) {
    if file.exists() {
        return;
    }
    let tmp = file.with_extension(format!("svg.{}", std::process::id()));
    if fs::write(&tmp, svg()).is_ok() {
        let _ = fs::rename(&tmp, file);
    }
}

// ───────────────────────────── bateria ─────────────────────────────

fn battery(dir: &Path) -> Option<PathBuf> {
    let mut supplies: Vec<String> = fs::read_dir("/sys/class/power_supply")
        .ok()?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    supplies.sort();

    let bat = supplies.iter().find(|n| n.starts_with("BAT"))?;
    let cap: i32 = read(format!("/sys/class/power_supply/{bat}/capacity"))?
        .parse()
        .unwrap_or(0);
    let plugged = supplies
        .iter()
        .filter(|n| n.starts_with("AC") || n.starts_with("ADP"))
        .any(|n| read(format!("/sys/class/power_supply/{n}/online")).as_deref() == Some("1"));

    let file = dir.join(format!("battery-{cap}-{}.svg", plugged as u8));
    write_once(&file, || battery_svg(cap, plugged));
    Some(file)
}

fn battery_svg(cap: i32, plugged: bool) -> String {
    // vermelho só com 10% ou menos e fora da tomada, igual ao Mac
    let fill = if cap <= 10 && !plugged { "#ff453a" } else { "#ffffff" };
    let mut w = 19.5 * cap as f64 / 100.0;
    if cap > 0 && w < 1.6 {
        w = 1.6;
    }

    let mut s = String::new();
    s += "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"54\" height=\"26\" viewBox=\"0 0 27 13\">\n";
    s += "<mask id=\"m\"><rect width=\"27\" height=\"13\" fill=\"#fff\"/>\n";
    if plugged {
        s += &format!("<path d=\"{BOLT}\" fill=\"#000\" stroke=\"#000\" stroke-width=\"2.4\" stroke-linejoin=\"round\"/>\n");
    }
    s += "</mask>\n";
    s += "<rect x=\"0.75\" y=\"0.75\" width=\"23\" height=\"11.5\" rx=\"3.6\" fill=\"none\" stroke=\"#fff\" stroke-opacity=\"0.45\" stroke-width=\"1.3\"/>\n";
    s += "<rect x=\"24.7\" y=\"4.3\" width=\"1.7\" height=\"4.4\" rx=\"0.85\" fill=\"#fff\" fill-opacity=\"0.45\"/>\n";
    s += &format!("<rect x=\"2.5\" y=\"2.5\" width=\"{w:.2}\" height=\"8\" rx=\"2\" fill=\"{fill}\" mask=\"url(#m)\"/>\n");
    if plugged {
        s += &format!("<path d=\"{BOLT}\" fill=\"#fff\" stroke=\"#fff\" stroke-width=\"0.4\" stroke-linejoin=\"round\"/>\n");
    }
    s += "</svg>\n";
    s
}

// ───────────────────────────── Wi-Fi ─────────────────────────────

fn nmcli(args: &[&str]) -> String {
    Command::new("nmcli")
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn wifi(dir: &Path) -> PathBuf {
    let level = if nmcli(&["-t", "-f", "WIFI", "radio"]).trim() == "enabled" {
        let list = nmcli(&["-t", "-f", "IN-USE,SIGNAL", "device", "wifi", "list", "--rescan", "no"]);
        let signal = list
            .lines()
            .filter_map(|l| l.split_once(':'))
            .find(|(in_use, _)| *in_use == "*")
            .and_then(|(_, sig)| sig.trim().parse::<i32>().ok());
        match signal {
            Some(s) if s >= 60 => "3",
            Some(s) if s >= 30 => "2",
            Some(_) => "1",
            None => "0", // ligado, mas sem conexão
        }
    } else {
        "off"
    };

    let file = dir.join(format!("wifi-{level}.svg"));
    write_once(&file, || {
        // opacidade de cada parte: ponto, arco do meio, arco de fora
        let (a1, a2, a3) = match level {
            "3" => ("1", "1", "1"),
            "2" => ("1", "1", "0.3"),
            "1" => ("1", "0.3", "0.3"),
            _ => ("0.3", "0.3", "0.3"),
        };
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="38" height="28" viewBox="0 0 19 14">
<path d="M9.5 13 L7.24 10.74 A3.2 3.2 0 0 1 11.76 10.74 Z" fill="#fff" fill-opacity="{a1}" stroke="#fff" stroke-opacity="{a1}" stroke-width="1.4" stroke-linejoin="round"/>
<path d="M5.04 8.54 A6.3 6.3 0 0 1 13.96 8.54" fill="none" stroke="#fff" stroke-opacity="{a2}" stroke-width="2.1" stroke-linecap="round"/>
<path d="M2.6 6.1 A9.75 9.75 0 0 1 16.4 6.1" fill="none" stroke="#fff" stroke-opacity="{a3}" stroke-width="2.1" stroke-linecap="round"/>
</svg>
"##
        )
    });
    file
}
