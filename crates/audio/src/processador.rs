//! Transforma amostras soltas em quadros de 10 ms a 48 kHz.

use nnnoiseless::DenoiseState;
use std::fmt;

/// Taxa interna: a do RNNoise.
pub const TAXA: u32 = 48_000;
/// 10 ms a 48 kHz.
pub const AMOSTRAS_POR_QUADRO: usize = DenoiseState::FRAME_SIZE;

/// Resultado de 10 ms de áudio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quadro {
    /// Volume em dBFS (0 = o máximo; silêncio fica perto de -90).
    pub db: f32,
    /// Chance de ser voz (0 a 1), se o filtro estiver ligado.
    pub chance_voz: Option<f32>,
}

pub struct Processador {
    /// Amostras de entrada para cada amostra de saída.
    passo: f64,
    fase: f64,
    anterior: f32,
    quadro: Vec<f32>,
    ruido: Option<Box<DenoiseState<'static>>>,
    saida: Vec<f32>,
}

impl fmt::Debug for Processador {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Processador")
            .field("passo", &self.passo)
            .field("filtro", &self.ruido.is_some())
            .finish_non_exhaustive()
    }
}

impl Processador {
    pub fn new(taxa_entrada: u32, filtro: bool) -> Self {
        Self {
            passo: f64::from(taxa_entrada.max(1)) / f64::from(TAXA),
            fase: 0.0,
            anterior: 0.0,
            quadro: Vec::with_capacity(AMOSTRAS_POR_QUADRO),
            ruido: filtro.then(DenoiseState::new),
            saida: vec![0.0; AMOSTRAS_POR_QUADRO],
        }
    }

    /// Recebe amostras mono (-1 a 1) e chama `cada` para cada quadro completo.
    pub fn alimentar(&mut self, mono: &[f32], mut cada: impl FnMut(Quadro)) {
        for &s in mono {
            // Reamostragem linear entre a amostra anterior e esta.
            while self.fase < 1.0 {
                let v = self.anterior + (s - self.anterior) * self.fase as f32;
                self.empurrar(v, &mut cada);
                self.fase += self.passo;
            }
            self.fase -= 1.0;
            self.anterior = s;
        }
    }

    fn empurrar(&mut self, v: f32, cada: &mut impl FnMut(Quadro)) {
        self.quadro.push(v);
        if self.quadro.len() < AMOSTRAS_POR_QUADRO {
            return;
        }
        let energia: f32 =
            self.quadro.iter().map(|x| x * x).sum::<f32>() / AMOSTRAS_POR_QUADRO as f32;
        let db = 10.0 * energia.max(1e-12).log10();
        let chance_voz = self.ruido.as_mut().map(|r| {
            // O RNNoise trabalha na escala de 16 bits.
            for x in &mut self.quadro {
                *x *= 32_767.0;
            }
            r.process_frame(&mut self.saida, &self.quadro)
        });
        self.quadro.clear();
        cada(Quadro { db, chance_voz });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seno(taxa: u32, freq: f32, amp: f32, segundos: f32) -> Vec<f32> {
        let n = (taxa as f32 * segundos) as usize;
        (0..n)
            .map(|i| amp * (2.0 * std::f32::consts::PI * freq * i as f32 / taxa as f32).sin())
            .collect()
    }

    fn quadros(taxa: u32, sinal: &[f32]) -> Vec<Quadro> {
        let mut p = Processador::new(taxa, false);
        let mut v = Vec::new();
        p.alimentar(sinal, |q| v.push(q));
        v
    }

    #[test]
    fn cem_quadros_por_segundo_em_qualquer_taxa() {
        for taxa in [16_000, 44_100, 48_000, 96_000] {
            let n = quadros(taxa, &seno(taxa, 440.0, 0.5, 1.0)).len();
            assert!((99..=100).contains(&n), "{taxa} Hz deu {n} quadros");
        }
    }

    #[test]
    fn volume_do_seno_bate_com_a_conta() {
        // Seno de amplitude 0,5: RMS = 0,354 -> -9,03 dBFS.
        for taxa in [44_100, 48_000] {
            let q = quadros(taxa, &seno(taxa, 440.0, 0.5, 0.5));
            let db = q[q.len() / 2].db;
            assert!((db + 9.03).abs() < 0.3, "{taxa} Hz deu {db}");
        }
    }

    #[test]
    fn silencio_fica_bem_baixo() {
        let q = quadros(48_000, &vec![0.0; 4_800]);
        assert!(q.iter().all(|q| q.db < -100.0));
    }

    #[test]
    fn filtro_da_uma_chance_entre_0_e_1() {
        let mut p = Processador::new(48_000, true);
        let mut v = Vec::new();
        p.alimentar(&seno(48_000, 300.0, 0.3, 0.2), |q| v.push(q));
        assert!(
            v.iter()
                .all(|q| q.chance_voz.is_some_and(|c| (0.0..=1.0).contains(&c)))
        );
    }
}
