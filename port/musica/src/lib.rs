//! Núcleo de música personalizada para Downhill Domination.
//! Rust puro, sin dependencias externas: preparado para ARMv7/Vita.

pub mod formato;
pub mod pcm;
pub mod vag;

pub use formato::{detectar_bytes, detectar_extension, Formato};
pub use pcm::{AudioPcm, PcmError};
pub use vag::{encode_vag, VagError};

pub const CANCIONES: usize = 20;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cancion {
    pub indice: u32,
    pub personalizada: u32,
}

pub fn lista(cantidad: usize, repetir: bool, mut semilla: u32) -> Option<[Cancion; CANCIONES]> {
    if cantidad > CANCIONES {
        return None;
    }
    let mut originales = core::array::from_fn::<_, CANCIONES, _>(|i| i as u32);
    for i in (1..CANCIONES).rev() {
        semilla = semilla.wrapping_mul(1664525).wrapping_add(1013904223);
        originales.swap(i, ((semilla >> 8) as usize) % (i + 1));
    }
    Some(core::array::from_fn(|i| {
        if i < cantidad || (repetir && cantidad != 0) {
            Cancion { indice: (i % cantidad) as u32, personalizada: 1 }
        } else {
            Cancion { indice: originales[i - cantidad], personalizada: 0 }
        }
    }))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn limites() {
        assert!(lista(21, false, 1).is_none());
        assert!(lista(0, true, 1).unwrap().iter().all(|c| c.personalizada == 0));
        assert!(lista(20, false, 1).unwrap().iter().all(|c| c.personalizada == 1));
    }

    #[test]
    fn repetir() {
        for (i, c) in lista(3, true, 1).unwrap().iter().enumerate() {
            assert_eq!(c.indice, (i % 3) as u32);
        }
    }

    #[test]
    fn originales_sin_repetir() {
        let l = lista(5, false, 1).unwrap();
        assert!(l[5..].iter().all(|c| c.personalizada == 0));
        let mut indices = [u32::MAX; CANCIONES];
        for (i, c) in l[5..].iter().enumerate() {
            indices[i] = c.indice;
        }
        for i in 0..indices.len() {
            for j in (i + 1)..indices.len() {
                assert_ne!(indices[i], indices[j]);
            }
        }
    }
}
