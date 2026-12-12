//! O que a janela, a bandeja e o motor dividem.

use crate::config::Config;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

/// Quantas colunas o medidor mostra (uma a cada 150 ms).
pub const COLUNAS_MEDIDOR: usize = 12;

/// A tecla do LoL em uso, fora de qualquer cadeado: o gancho de pânico lê
/// daqui sem risco de travar num `Mutex` que a thread em pânico segura.
static TECLA_LOL: AtomicU64 = AtomicU64::new(0);

pub fn guardar_tecla_lol(t: teclas::Tecla) {
    TECLA_LOL.store(t.para_u64(), Ordering::Relaxed);
}

pub fn tecla_lol_atual() -> Option<teclas::Tecla> {
    teclas::Tecla::de_u64(TECLA_LOL.load(Ordering::Relaxed))
}

/// Qual tecla está sendo escolhida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alvo {
    Sua,
    Lol,
}

/// Estado ao vivo, escrito pelo motor.
#[derive(Debug, Clone)]
pub struct Vivo {
    /// A tecla do LoL está apertada agora.
    pub apertada: bool,
    /// O microfone estaria aberto (sem contar "só no LoL").
    pub quer_falar: bool,
    pub lol_na_frente: bool,
    /// Volume por coluna do medidor, do mais antigo ao mais novo (dBFS).
    pub historico: VecDeque<f32>,
    pub erro_mic: Option<String>,
    pub nome_mic: Option<String>,
    pub microfones: Vec<String>,
    /// O Windows recusou apertar a tecla (LoL aberto como administrador).
    pub envio_recusado: bool,
    pub capturando: Option<Alvo>,
    /// Quando o teste de atalho vai apertar a tecla.
    pub teste_em: Option<Instant>,
}

impl Default for Vivo {
    fn default() -> Self {
        Self {
            apertada: false,
            quer_falar: false,
            lol_na_frente: false,
            historico: VecDeque::from(vec![nucleo::DB_MIN; COLUNAS_MEDIDOR]),
            erro_mic: None,
            nome_mic: None,
            microfones: Vec::new(),
            envio_recusado: false,
            capturando: None,
            teste_em: None,
        }
    }
}

#[derive(Debug, Default)]
pub struct Dados {
    pub config: Config,
    pub vivo: Vivo,
}

/// Pedidos da janela e da bandeja para o motor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comando {
    /// `Dados::config` mudou: aplicar e salvar.
    ConfigMudou,
    Capturar(Alvo),
    CancelarCaptura,
    /// Apertar a tecla do LoL daqui a 3 s, para gravar o atalho.
    Testar,
    Sair,
}

type Aviso = Arc<dyn Fn() + Send + Sync>;

/// Tudo que é dividido entre as threads.
#[derive(Clone)]
pub struct Estado {
    dados: Arc<Mutex<Dados>>,
    comandos: Sender<Comando>,
    acordar_motor: Arc<Mutex<Option<Aviso>>>,
    ui: Arc<Mutex<Option<egui::Context>>>,
    bandeja: Arc<Mutex<Option<Aviso>>>,
}

impl std::fmt::Debug for Estado {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Estado").finish_non_exhaustive()
    }
}

impl Estado {
    pub fn new(config: Config, comandos: Sender<Comando>) -> Self {
        guardar_tecla_lol(config.tecla_lol);
        Self {
            dados: Arc::new(Mutex::new(Dados {
                config,
                vivo: Vivo::default(),
            })),
            comandos,
            acordar_motor: Arc::default(),
            ui: Arc::default(),
            bandeja: Arc::default(),
        }
    }

    pub fn dados(&self) -> MutexGuard<'_, Dados> {
        // Um pânico com o cadeado na mão não pode travar o app inteiro.
        self.dados.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn mandar(&self, c: Comando) {
        let _ = self.comandos.send(c);
        if let Some(a) = self.acordar_motor.lock().ok().and_then(|g| g.clone()) {
            a();
        }
    }

    /// Muda a configuração e avisa o motor.
    pub fn mudar_config(&self, f: impl FnOnce(&mut Config)) {
        f(&mut self.dados().config);
        self.mandar(Comando::ConfigMudou);
    }

    pub fn definir_acordar_motor(&self, a: Aviso) {
        *self.acordar_motor.lock().unwrap_or_else(|e| e.into_inner()) = Some(a);
    }

    pub fn definir_ui(&self, ctx: Option<egui::Context>) {
        *self.ui.lock().unwrap_or_else(|e| e.into_inner()) = ctx;
    }

    pub fn definir_bandeja(&self, a: Aviso) {
        *self.bandeja.lock().unwrap_or_else(|e| e.into_inner()) = Some(a);
    }

    /// O estado ao vivo mudou: redesenhar a janela (se aberta) e o ícone.
    pub fn avisar_mudanca(&self, icone_tambem: bool) {
        if let Some(ctx) = self.ui.lock().ok().and_then(|g| g.clone()) {
            ctx.request_repaint();
        }
        if icone_tambem && let Some(b) = self.bandeja.lock().ok().and_then(|g| g.clone()) {
            b();
        }
    }
}
