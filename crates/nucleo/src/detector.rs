//! Detecção de voz por volume, com atraso para abrir e para fechar.

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// O que a pessoa ajusta no modo de voz.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AjustesVoz {
    /// Volume mínimo para abrir, em dBFS (-60 a 0).
    pub limite_db: f32,
    /// Quanto tempo de silêncio até fechar.
    pub segurar_ms: u32,
    /// Exigir que o filtro de ruído reconheça voz (ignora teclado e mouse).
    pub filtro: bool,
}

impl Default for AjustesVoz {
    fn default() -> Self {
        Self {
            limite_db: -38.0,
            segurar_ms: 400,
            filtro: true,
        }
    }
}

/// Faixa do medidor e do limite.
pub const DB_MIN: f32 = -60.0;
pub const DB_MAX: f32 = 0.0;
/// Quadros seguidos acima do limite para abrir (2 × 10 ms).
const QUADROS_PARA_ABRIR: u8 = 2;
/// Chance média mínima de ser voz para abrir, com o filtro ligado.
const CHANCE_PARA_ABRIR: f32 = 0.5;
/// Já falando, abaixo disto o som não segura o microfone aberto.
const CHANCE_PARA_MANTER: f32 = 0.4;
/// Peso do quadro novo na média da chance (estalo de tecla dura 1 quadro, voz dura vários).
const PESO_CHANCE: f32 = 0.3;
/// Sem áudio por este tempo, a voz fecha (o microfone sumiu).
const SEM_AUDIO: Duration = Duration::from_millis(250);

#[derive(Debug)]
pub struct DetectorVoz {
    ajustes: AjustesVoz,
    ativo: bool,
    seguidos: u8,
    ultimo_som: Duration,
    ultimo_quadro: Option<Duration>,
    nivel_db: f32,
    chance_media: f32,
}

impl DetectorVoz {
    pub fn new(ajustes: AjustesVoz) -> Self {
        Self {
            ajustes,
            ativo: false,
            seguidos: 0,
            ultimo_som: Duration::ZERO,
            ultimo_quadro: None,
            nivel_db: DB_MIN,
            chance_media: 0.0,
        }
    }

    pub fn ativo(&self) -> bool {
        self.ativo
    }

    /// Último volume medido, em dBFS, preso entre -60 e 0.
    pub fn nivel_db(&self) -> f32 {
        self.nivel_db
    }

    pub fn ajustes(&self) -> AjustesVoz {
        self.ajustes
    }

    pub fn mudar_ajustes(&mut self, ajustes: AjustesVoz) {
        self.ajustes = ajustes;
    }

    pub fn zerar(&mut self) {
        self.ativo = false;
        self.seguidos = 0;
        self.ultimo_quadro = None;
        self.chance_media = 0.0;
    }

    pub fn quadro(&mut self, db: f32, chance_voz: Option<f32>, agora: Duration) {
        self.nivel_db = db.clamp(DB_MIN, DB_MAX);
        self.ultimo_quadro = Some(agora);
        let alto = db >= self.ajustes.limite_db;
        let parece_voz = match chance_voz {
            Some(c) if self.ajustes.filtro => {
                self.chance_media += PESO_CHANCE * (c - self.chance_media);
                let minimo = if self.ativo {
                    CHANCE_PARA_MANTER
                } else {
                    CHANCE_PARA_ABRIR
                };
                self.chance_media >= minimo
            }
            _ => true,
        };
        if alto && parece_voz {
            self.seguidos = self.seguidos.saturating_add(1);
            if self.seguidos >= QUADROS_PARA_ABRIR {
                self.ativo = true;
            }
            if self.ativo {
                self.ultimo_som = agora;
            }
        } else {
            self.seguidos = 0;
            self.fechar_se_quieto(agora);
        }
    }

    pub fn tique(&mut self, agora: Duration) {
        if let Some(q) = self.ultimo_quadro
            && agora.saturating_sub(q) >= SEM_AUDIO
        {
            self.nivel_db = DB_MIN;
            self.seguidos = 0;
        }
        self.fechar_se_quieto(agora);
    }

    fn fechar_se_quieto(&mut self, agora: Duration) {
        let segurar = Duration::from_millis(u64::from(self.ajustes.segurar_ms));
        if self.ativo && self.seguidos == 0 && agora.saturating_sub(self.ultimo_som) >= segurar {
            self.ativo = false;
        }
    }
}
