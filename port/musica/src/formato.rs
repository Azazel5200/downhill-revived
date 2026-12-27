//! Detección ligera de formatos de audio. No decodifica todavía; evita dependencias pesadas en Vita.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formato {
    Mp3,
    M4aAac,
    Opus,
    Wma,
    Wav,
    Flac,
    Desconocido,
}

pub fn detectar_extension(path: &str) -> Formato {
    let nombre = path.rsplit(['/', '\']).next().unwrap_or(path);
    let ext = nombre.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    match ext.as_deref() {
        Some("mp3") => Formato::Mp3,
        Some("m4a") | Some("aac") | Some("mp4") => Formato::M4aAac,
        Some("opus") => Formato::Opus,
        Some("wma") => Formato::Wma,
        Some("wav") => Formato::Wav,
        Some("flac") => Formato::Flac,
        _ => Formato::Desconocido,
    }
}

pub fn detectar_bytes(path: &str, datos: &[u8]) -> Formato {
    if datos.len() >= 12 && &datos[0..4] == b"RIFF" && &datos[8..12] == b"WAVE" {
        return Formato::Wav;
    }
    if datos.len() >= 4 && &datos[0..4] == b"fLaC" {
        return Formato::Flac;
    }
    if datos.len() >= 8 && &datos[0..4] == b"OggS" && datos.windows(8).any(|w| w == b"OpusHead") {
        return Formato::Opus;
    }
    if datos.len() >= 3 && (&datos[0..3] == b"ID3" || datos[0] == 0xFF) {
        return Formato::Mp3;
    }
    if datos.len() >= 12 && &datos[4..8] == b"ftyp" {
        return Formato::M4aAac;
    }
    detectar_extension(path)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn extensiones() {
        assert_eq!(detectar_extension("MUSICA/tema.MP3"), Formato::Mp3);
        assert_eq!(detectar_extension("tema.m4a"), Formato::M4aAac);
        assert_eq!(detectar_extension("tema.wma"), Formato::Wma);
    }
    #[test]
    fn cabeceras() {
        assert_eq!(detectar_bytes("x.bin", b"RIFFxxxxWAVE"), Formato::Wav);
        assert_eq!(detectar_bytes("x.bin", b"fLaC"), Formato::Flac);
        assert_eq!(detectar_bytes("x.bin", b"OggS----OpusHead"), Formato::Opus);
    }
}
