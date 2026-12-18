//! NASA görüntülerinden hazırlanmış dokuların yüklenmesi.
//!
//! Dokular `tools/nasa_dokular.py` ile üretilir ve
//! `/usr/share/gunessistemi/dokular/` altına kurulur. Dosya bulunamazsa
//! program içinde üretilen dokuya dönülür.

use std::path::PathBuf;
use std::sync::OnceLock;

use crate::texture::Texture;

/// Doku dizini: `GUNESSISTEMI_DOKULAR`, kurulu dizin ya da kaynak ağacı.
fn dir() -> Option<&'static PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let mut c: Vec<PathBuf> = Vec::new();
        if let Some(p) = std::env::var_os("GUNESSISTEMI_DOKULAR") {
            c.push(p.into());
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(prefix) = exe.parent().and_then(|p| p.parent()) {
                c.push(prefix.join("share/gunessistemi/dokular"));
            }
        }
        c.push("/usr/share/gunessistemi/dokular".into());
        c.push(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/dokular").into());
        c.into_iter().find(|p| p.join("dunya.jpg").is_file())
    })
    .as_ref()
}

/// Doku dosyası kurulu mu?
pub fn available(name: &str) -> bool {
    dir().is_some_and(|d| d.join(name).is_file())
}

/// JPEG dosyasını dokuya çevirir (gri görüntüler üç kanala yayılır).
pub fn load(name: &str) -> Option<Texture> {
    let path = dir()?.join(name);
    let file = std::fs::File::open(&path).ok()?;
    let mut dec = jpeg_decoder::Decoder::new(std::io::BufReader::new(file));
    let data = match dec.decode() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            return None;
        }
    };
    let info = dec.info()?;
    let (w, h) = (info.width as usize, info.height as usize);
    let px: Vec<u32> = match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => data.chunks_exact(3).map(|c| (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32).collect(),
        jpeg_decoder::PixelFormat::L8 => data.iter().map(|&v| (v as u32) * 0x010101).collect(),
        _ => return None,
    };
    (px.len() == w * h).then_some(Texture { w, h, px })
}
