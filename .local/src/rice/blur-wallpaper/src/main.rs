//! Gera uma cópia desfocada de uma imagem (usada como fundo do swaylock).
//!
//! Uso: blur-wallpaper <entrada> <saída> [intensidade]
//!   intensidade: desvio padrão do desfoque, em pixels da imagem original (padrão 25)
//!   a saída é JPEG (qualidade 92) ou PNG, conforme a extensão

use image::codecs::jpeg::JpegEncoder;
use image::imageops::fast_blur;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 || args.len() > 3 {
        eprintln!("uso: blur-wallpaper <entrada> <saída> [intensidade=25]");
        exit(1);
    }
    let sigma: f32 = match args.get(2).map(|s| s.parse()) {
        None => 25.0,
        Some(Ok(v)) if v > 0.0 => v,
        _ => {
            eprintln!("intensidade inválida: {}", args[2]);
            exit(1);
        }
    };

    let img = match image::open(&args[0]) {
        Ok(img) => img.to_rgb8(),
        Err(e) => {
            eprintln!("não consegui abrir {}: {e}", args[0]);
            exit(1);
        }
    };
    let blurred = fast_blur(&img, sigma);

    let out = Path::new(&args[1]);
    let jpeg = out
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"));
    let result = if jpeg {
        File::create(out)
            .map_err(image::ImageError::IoError)
            .and_then(|f| blurred.write_with_encoder(JpegEncoder::new_with_quality(BufWriter::new(f), 92)))
    } else {
        blurred.save(out)
    };
    if let Err(e) = result {
        eprintln!("não consegui salvar {}: {e}", out.display());
        exit(1);
    }
    println!("{}", out.display());
}
