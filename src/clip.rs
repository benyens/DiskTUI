//! Los últimos segundos de audio en estéreo, para los videos con sonido.
//!
//! La fuente de audio (el tap del archivo o la captura) escribe cada cuadro estéreo desde
//! su hilo sin bloquear nunca: un anillo de atómicos más un contador de cuadros escritos.
//! Quien graba anota el contador al empezar y, al terminar, copia lo que se escribió entre
//! medio. Hay un solo escritor a la vez: la fuente que está sonando.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// Cuadros que guarda el anillo: 12 s a 48 kHz (unos 4,6 MB).
const FRAMES: usize = 12 * 48_000;

pub struct ClipRing {
    /// Izquierda y derecha intercaladas, como bits de `f32`.
    samples: Box<[AtomicU32]>,
    /// Cuadros escritos desde que se creó.
    written: AtomicU64,
    /// Frecuencia de muestreo: la misma que fija la fuente en el `Link`.
    rate: Arc<AtomicU32>,
}

impl ClipRing {
    pub fn new(rate: Arc<AtomicU32>) -> Self {
        Self::with_frames(FRAMES, rate)
    }

    fn with_frames(frames: usize, rate: Arc<AtomicU32>) -> Self {
        let samples = (0..frames * 2).map(|_| AtomicU32::new(0)).collect();
        ClipRing { samples, written: AtomicU64::new(0), rate }
    }

    /// Capacidad, en cuadros.
    pub fn frames(&self) -> usize {
        self.samples.len() / 2
    }

    /// Un cuadro estéreo, desde el hilo de audio.
    #[inline]
    pub fn push(&self, left: f32, right: f32) {
        let n = self.written.load(Ordering::Relaxed);
        let i = (n % self.frames() as u64) as usize * 2;
        self.samples[i].store(left.to_bits(), Ordering::Relaxed);
        self.samples[i + 1].store(right.to_bits(), Ordering::Relaxed);
        // Release: quien lea este contador ve también las muestras de arriba.
        self.written.store(n + 1, Ordering::Release);
    }

    /// Cuadros escritos hasta ahora: la marca de tiempo que usa [`ClipRing::copy`].
    pub fn written(&self) -> u64 {
        self.written.load(Ordering::Acquire)
    }

    pub fn sample_rate(&self) -> u32 {
        self.rate.load(Ordering::Relaxed)
    }

    /// Copia los cuadros escritos entre las marcas `from` y `to`. `None` si una parte ya se
    /// sobrescribió (se pidió algo demasiado viejo).
    pub fn copy(&self, from: u64, to: u64) -> Option<Vec<[f32; 2]>> {
        let cap = self.frames() as u64;
        let to = to.min(self.written());
        let from = from.min(to);
        // La fuente sigue escribiendo mientras se copia: se deja un margen.
        let margin = (cap / 16).max(1);
        if self.written() - from + margin > cap {
            return None;
        }
        let read = |n: u64| {
            let i = (n % cap) as usize * 2;
            [f32::from_bits(self.samples[i].load(Ordering::Relaxed)), f32::from_bits(self.samples[i + 1].load(Ordering::Relaxed))]
        };
        let out: Vec<[f32; 2]> = (from..to).map(read).collect();
        // Si mientras tanto se escribió encima de lo copiado, no sirve.
        (self.written() - from <= cap).then_some(out)
    }
}

/// WAV de 16 bits en estéreo.
pub fn wav(frames: &[[f32; 2]], rate: u32) -> Vec<u8> {
    let data = (frames.len() * 4) as u32;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&2u16.to_le_bytes()); // canales
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 4).to_le_bytes()); // bytes por segundo
    out.extend_from_slice(&4u16.to_le_bytes()); // bytes por cuadro
    out.extend_from_slice(&16u16.to_le_bytes()); // bits por muestra
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for frame in frames {
        for s in frame {
            out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(frames: usize) -> ClipRing {
        ClipRing::with_frames(frames, Arc::new(AtomicU32::new(48_000)))
    }

    #[test]
    fn copies_what_was_written_between_two_marks() {
        let r = ring(1000);
        for i in 0..100 {
            r.push(i as f32, -(i as f32));
        }
        let start = r.written();
        for i in 100..400 {
            r.push(i as f32, -(i as f32));
        }
        let clip = r.copy(start, r.written()).unwrap();
        assert_eq!(clip.len(), 300);
        assert_eq!(clip[0], [100.0, -100.0]);
        assert_eq!(clip[299], [399.0, -399.0]);
        // Pedir más allá de lo escrito se corta en lo escrito.
        assert_eq!(r.copy(start, start + 10_000).unwrap().len(), 300);
        assert_eq!(r.sample_rate(), 48_000);
    }

    #[test]
    fn too_old_is_refused_after_the_ring_wraps() {
        let r = ring(1000);
        let start = r.written();
        for i in 0..2500 {
            r.push(i as f32, 0.0);
        }
        assert!(r.copy(start, r.written()).is_none());
        // Lo reciente, sí, aunque el anillo ya dio vueltas.
        let recent = r.written() - 500;
        let clip = r.copy(recent, r.written()).unwrap();
        assert_eq!(clip.first().unwrap()[0], 2000.0);
    }

    #[test]
    fn wav_header_matches_the_data() {
        let bytes = wav(&[[0.5, -0.5], [1.0, -2.0]], 44_100);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize, bytes.len() - 8);
        assert_eq!(u32::from_le_bytes(bytes[24..28].try_into().unwrap()), 44_100);
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), 8);
        // Muestras recortadas a ±1.
        assert_eq!(i16::from_le_bytes([bytes[48], bytes[49]]), 32767);
        assert_eq!(i16::from_le_bytes([bytes[50], bytes[51]]), -32767);
    }
}
