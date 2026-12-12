//! Regras do League to Talk, sem nada de Windows.
//!
//! O [`Motor`] recebe o que acontece (a sua tecla, o volume do microfone, a
//! janela do LoL na frente ou não, o relógio) e responde se a tecla do LoL tem
//! que ser apertada ou solta. Tudo aqui é puro e testável em qualquer sistema.

use serde::{Deserialize, Serialize};
use std::time::Duration;

mod detector;
pub use detector::{AjustesVoz, DB_MAX, DB_MIN, DetectorVoz};

/// Como a sua tecla controla o microfone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Modo {
    /// Aperta uma vez abre, aperta de novo fecha.
    #[default]
    Alternar,
    /// Aberto o tempo todo; enquanto segura a sua tecla, fecha.
    SegurarParaCalar,
    /// Aberto o tempo todo; a sua tecla liga e desliga o mudo.
    SempreAberto,
    /// Abre quando você fala; segurar a sua tecla cala.
    Voz,
}

impl Modo {
    /// Todos os modos, na ordem em que aparecem na tela.
    pub const TODOS: [Modo; 4] = [
        Modo::Alternar,
        Modo::SegurarParaCalar,
        Modo::SempreAberto,
        Modo::Voz,
    ];
}

/// O que o motor manda fazer com a tecla do LoL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    Apertar,
    Soltar,
}

/// Tempo que a tecla fica apertada no teste "gravar o atalho no LoL".
pub const DURACAO_TESTE: Duration = Duration::from_millis(400);
/// Espera antes do teste: dá tempo de voltar ao LoL e clicar no campo do atalho.
pub const ESPERA_TESTE: Duration = Duration::from_secs(5);

/// A máquina de estados. `agora` é sempre o tempo desde o início do programa.
#[derive(Debug)]
pub struct Motor {
    modo: Modo,
    so_no_lol: bool,
    /// Alternar: microfone aberto. SempreAberto: mudo ligado.
    chave: bool,
    segurando: bool,
    lol_na_frente: bool,
    voz: DetectorVoz,
    /// Janela do teste de atalho: aperta em `.0`, solta em `.1`.
    teste: Option<(Duration, Duration)>,
    tecla_apertada: bool,
}

impl Motor {
    pub fn new(modo: Modo, so_no_lol: bool, ajustes: AjustesVoz) -> Self {
        Self {
            modo,
            so_no_lol,
            chave: false,
            segurando: false,
            lol_na_frente: false,
            voz: DetectorVoz::new(ajustes),
            teste: None,
            tecla_apertada: false,
        }
    }

    pub fn modo(&self) -> Modo {
        self.modo
    }

    /// A tecla do LoL está apertada agora?
    pub fn tecla_apertada(&self) -> bool {
        self.tecla_apertada
    }

    /// O microfone estaria aberto, sem contar a regra "só no LoL"?
    /// É o que a tela mostra.
    pub fn quer_falar(&self) -> bool {
        match self.modo {
            Modo::Alternar => self.chave,
            Modo::SegurarParaCalar => !self.segurando,
            Modo::SempreAberto => !self.chave,
            Modo::Voz => self.voz.ativo() && !self.segurando,
        }
    }

    pub fn voz(&self) -> &DetectorVoz {
        &self.voz
    }

    pub fn teste_agendado(&self) -> bool {
        self.teste.is_some()
    }

    pub fn mudar_modo(&mut self, modo: Modo) -> Option<Acao> {
        if modo != self.modo {
            self.modo = modo;
            self.chave = false;
            self.voz.zerar();
        }
        self.decidir()
    }

    pub fn mudar_so_no_lol(&mut self, ligado: bool) -> Option<Acao> {
        self.so_no_lol = ligado;
        self.decidir()
    }

    pub fn mudar_ajustes_voz(&mut self, ajustes: AjustesVoz) {
        self.voz.mudar_ajustes(ajustes);
    }

    pub fn tecla_desceu(&mut self) -> Option<Acao> {
        if self.segurando {
            // Repetição automática do teclado: não conta como novo toque.
            return None;
        }
        self.segurando = true;
        if matches!(self.modo, Modo::Alternar | Modo::SempreAberto) {
            self.chave = !self.chave;
        }
        self.decidir()
    }

    pub fn tecla_subiu(&mut self) -> Option<Acao> {
        self.segurando = false;
        self.decidir()
    }

    pub fn foco_lol(&mut self, na_frente: bool) -> Option<Acao> {
        self.lol_na_frente = na_frente;
        self.decidir()
    }

    /// Um quadro de 10 ms de áudio. `chance_voz` vem do filtro de ruído, se ligado.
    pub fn nivel(&mut self, db: f32, chance_voz: Option<f32>, agora: Duration) -> Option<Acao> {
        self.voz.quadro(db, chance_voz, agora);
        self.decidir_em(agora)
    }

    /// Passagem do tempo sem áudio novo (fecha a voz se o microfone parou).
    pub fn tique(&mut self, agora: Duration) -> Option<Acao> {
        self.voz.tique(agora);
        self.decidir_em(agora)
    }

    /// Agenda o teste: espera 5 s e aperta a tecla do LoL por 400 ms,
    /// mesmo fora do jogo, para a pessoa gravar o atalho nas configurações do LoL.
    pub fn agendar_teste(&mut self, agora: Duration) {
        let inicio = agora + ESPERA_TESTE;
        self.teste = Some((inicio, inicio + DURACAO_TESTE));
    }

    /// Solta tudo. Chamado ao sair ou quando algo dá errado.
    pub fn soltar_tudo(&mut self) -> Option<Acao> {
        self.teste = None;
        self.transicao(false)
    }

    fn decidir(&mut self) -> Option<Acao> {
        let liberado = !self.so_no_lol || self.lol_na_frente;
        self.transicao(liberado && self.quer_falar())
    }

    fn decidir_em(&mut self, agora: Duration) -> Option<Acao> {
        if let Some((inicio, fim)) = self.teste {
            if agora >= fim {
                self.teste = None;
            } else if agora >= inicio {
                return self.transicao(true);
            } else {
                return self.transicao(false);
            }
        }
        self.decidir()
    }

    fn transicao(&mut self, apertada: bool) -> Option<Acao> {
        if apertada == self.tecla_apertada {
            return None;
        }
        self.tecla_apertada = apertada;
        Some(if apertada {
            Acao::Apertar
        } else {
            Acao::Soltar
        })
    }
}

#[cfg(test)]
mod tests;
