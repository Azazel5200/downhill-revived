//! Representación PCM intermedia, independiente del formato de entrada.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioPcm {
    pub sample_rate: u32,
    pub channels: u8,
    /// Muestras intercaladas por frame: LRLR... cuando hay dos canales.
    pub samples: Vec<i16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PcmError {
    FrecuenciaInvalida,
    CanalesInvalidos,
    DatosIncompletos,
    FrecuenciaDestinoInvalida,
}

impl AudioPcm {
    pub fn nuevo(sample_rate: u32, channels: u8, samples: Vec<i16>) -> Result<Self, PcmError> {
        if sample_rate == 0 { return Err(PcmError::FrecuenciaInvalida); }
        if channels == 0 || channels > 2 { return Err(PcmError::CanalesInvalidos); }
        if samples.len() % channels as usize != 0 { return Err(PcmError::DatosIncompletos); }
        Ok(Self { sample_rate, channels, samples })
    }

    pub fn frames(&self) -> usize { self.samples.len() / self.channels as usize }

    pub fn mono(&self) -> Self {
        if self.channels == 1 { return self.clone(); }
        let mut out = Vec::with_capacity(self.frames());
        for frame in self.samples.chunks_exact(2) {
            out.push(((frame[0] as i32 + frame[1] as i32) / 2) as i16);
        }
        Self { sample_rate: self.sample_rate, channels: 1, samples: out }
    }

    pub fn remuestrear_lineal(&self, destino: u32) -> Result<Self, PcmError> {
        if destino == 0 { return Err(PcmError::FrecuenciaDestinoInvalida); }
        if destino == self.sample_rate || self.frames() < 2 { return Ok(self.clone()); }
        let frames_salida = ((self.frames() as u64 * destino as u64 + self.sample_rate as u64 / 2)
            / self.sample_rate as u64) as usize;
        let canales = self.channels as usize;
        let mut out = Vec::with_capacity(frames_salida * canales);
        for n in 0..frames_salida {
            let pos_num = n as u64 * self.sample_rate as u64;
            let base = (pos_num / destino as u64) as usize;
            let frac_num = (pos_num % destino as u64) as i64;
            let a = base.min(self.frames() - 1);
            let b = (base + 1).min(self.frames() - 1);
            for c in 0..canales {
                let va = self.samples[a * canales + c] as i64;
                let vb = self.samples[b * canales + c] as i64;
                let v = va + (vb - va) * frac_num / destino as i64;
                out.push(v.clamp(i16::MIN as i64, i16::MAX as i64) as i16);
            }
        }
        Ok(Self { sample_rate: destino, channels: self.channels, samples: out })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn mezcla_estereo() {
        let p = AudioPcm::nuevo(48000, 2, vec![1000, -1000, 3000, 1000]).unwrap().mono();
        assert_eq!(p.samples, vec![0, 2000]);
    }
    #[test]
    fn remuestreo_conserva_extremos() {
        let p = AudioPcm::nuevo(2, 1, vec![0, 1000]).unwrap().remuestrear_lineal(4).unwrap();
        assert_eq!(p.samples.len(), 8);
        assert_eq!(p.samples[0], 0);
        assert_eq!(*p.samples.last().unwrap(), 1000);
    }
}
