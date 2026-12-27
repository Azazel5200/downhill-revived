//! Codificador VAGp mínimo y determinista para audio mono de PS2/PSP.
//! Usa predictor 0 como primera versión funcional. La calidad se mejorará con
//! los cinco filtros SPU2 después de validar la reproducción en Vita.

use crate::pcm::AudioPcm;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VagError {
    SinAudio,
    FrecuenciaInvalida,
    NombreLargo,
}

pub fn encode_vag(audio: &AudioPcm, nombre: &str) -> Result<Vec<u8>, VagError> {
    if audio.samples.is_empty() { return Err(VagError::SinAudio); }
    if audio.sample_rate == 0 || audio.sample_rate > 48000 { return Err(VagError::FrecuenciaInvalida); }
    let pcm = audio.mono();
    if nombre.as_bytes().len() > 16 { return Err(VagError::NombreLargo); }

    let bloques = (pcm.samples.len() + 27) / 28;
    let mut out = Vec::with_capacity(48 + bloques * 16);
    out.extend_from_slice(b"VAGp");
    out.extend_from_slice(&0x20u32.to_be_bytes());
    out.extend_from_slice(&0u32.to_be_bytes());
    out.extend_from_slice(&((bloques * 16) as u32).to_be_bytes());
    out.extend_from_slice(&pcm.sample_rate.to_be_bytes());
    out.extend_from_slice(&[0u8; 16]);
    let mut etiqueta = [0u8; 16];
    etiqueta[..nombre.len()].copy_from_slice(nombre.as_bytes());
    out.extend_from_slice(&etiqueta);

    for bloque in 0..bloques {
        let inicio = bloque * 28;
        let mut muestras = [0i16; 28];
        let disponibles = (pcm.samples.len() - inicio).min(28);
        muestras[..disponibles].copy_from_slice(&pcm.samples[inicio..inicio + disponibles]);
        let (shift, nibbles) = cuantizar(&muestras);
        out.push(shift);
        out.push(if bloque + 1 == bloques { 1 } else { 0 });
        for i in 0..14 {
            let bajo = (nibbles[i * 2] as u8) & 0x0f;
            let alto = (nibbles[i * 2 + 1] as u8) & 0x0f;
            out.push(bajo | (alto << 4));
        }
    }
    Ok(out)
}

fn cuantizar(muestras: &[i16; 28]) -> (u8, [i8; 28]) {
    let mut mejor_shift = 12u8;
    let mut mejor_error = i128::MAX;
    let mut mejor = [0i8; 28];
    for shift in 0..=12u8 {
        let mut n = [0i8; 28];
        let mut error = 0i128;
        for (i, &m) in muestras.iter().enumerate() {
            let escala = 1i64 << shift;
            let q = ((m as i64 * escala + if m >= 0 { 2048 } else { -2048 }) / 4096)
                .clamp(-8, 7);
            n[i] = q as i8;
            let reconstruida = q * 4096 / escala;
            let d = m as i64 - reconstruida;
            error += d as i128 * d as i128;
        }
        if error < mejor_error {
            mejor_error = error;
            mejor_shift = shift;
            mejor = n;
        }
    }
    (mejor_shift, mejor)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::pcm::AudioPcm;
    #[test]
    fn cabecera_y_tamano() {
        let p = AudioPcm::nuevo(48000, 1, vec![0; 28]).unwrap();
        let v = encode_vag(&p, "prueba").unwrap();
        assert_eq!(&v[0..4], b"VAGp");
        assert_eq!(u32::from_be_bytes(v[12..16].try_into().unwrap()), 16);
        assert_eq!(v.len(), 64);
        assert!(v[48] <= 12);
        assert_eq!(v[49], 1);
    }
    #[test]
    fn convierte_estereo() {
        let p = AudioPcm::nuevo(44100, 2, [1000, 1000].repeat(28)).unwrap();
        assert_eq!(encode_vag(&p, "x").unwrap().len(), 64);
    }
}
