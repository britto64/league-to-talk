//! Dois bipes curtos, gerados aqui mesmo: subindo = abriu, descendo = fechou.

use std::sync::OnceLock;

const TAXA: u32 = 44_100;

/// Notas em Hz, cada uma com 55 ms.
fn bipe(notas: &[f32]) -> Vec<u8> {
    let por_nota = (TAXA as f32 * 0.055) as usize;
    let mut amostras: Vec<i16> = Vec::with_capacity(por_nota * notas.len());
    for &f in notas {
        for i in 0..por_nota {
            let t = i as f32 / TAXA as f32;
            // Sobe e desce rápido para não estalar.
            let env = (i as f32 / 200.0).min(1.0) * ((por_nota - i) as f32 / 600.0).min(1.0);
            let v = (2.0 * std::f32::consts::PI * f * t).sin() * 0.22 * env;
            amostras.push((v * f32::from(i16::MAX)) as i16);
        }
    }
    wav(&amostras)
}

/// Um WAV mono de 16 bits.
fn wav(amostras: &[i16]) -> Vec<u8> {
    let dados = (amostras.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + dados as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + dados).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&TAXA.to_le_bytes());
    b.extend_from_slice(&(TAXA * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&dados.to_le_bytes());
    for a in amostras {
        b.extend_from_slice(&a.to_le_bytes());
    }
    b
}

fn abriu() -> &'static [u8] {
    static S: OnceLock<Vec<u8>> = OnceLock::new();
    S.get_or_init(|| bipe(&[660.0, 990.0]))
}

fn fechou() -> &'static [u8] {
    static S: OnceLock<Vec<u8>> = OnceLock::new();
    S.get_or_init(|| bipe(&[990.0, 660.0]))
}

/// Toca o bipe sem esperar.
pub fn tocar(aberto: bool) {
    let som = if aberto { abriu() } else { fechou() };
    #[cfg(windows)]
    {
        use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
        // SAFETY: o WAV é 'static (OnceLock), então continua vivo enquanto toca.
        unsafe {
            PlaySoundW(
                som.as_ptr().cast(),
                std::ptr::null_mut(),
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            )
        };
    }
    #[cfg(not(windows))]
    let _ = som;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_bem_formado() {
        let s = abriu();
        assert_eq!(&s[0..4], b"RIFF");
        assert_eq!(
            u32::from_le_bytes(s[4..8].try_into().unwrap()) as usize,
            s.len() - 8
        );
        // 2 notas × 55 ms ≈ 110 ms.
        let ms = (s.len() - 44) as f32 / 2.0 / TAXA as f32 * 1000.0;
        assert!((105.0..115.0).contains(&ms));
    }
}
