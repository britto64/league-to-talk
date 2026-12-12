//! A thread do motor: ouve a sua tecla, lê o microfone quando precisa,
//! pergunta ao núcleo o que fazer e aperta ou solta a tecla do LoL.

use crate::config::Config;
use crate::estado::{Alvo, COLUNAS_MEDIDOR, Comando, Estado};
use crate::{sistema, som};
use nucleo::{Acao, DB_MIN, Modo, Motor};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};
use teclas::{Escuta, EventoTecla, Tecla};

const ESC: u16 = 0x1B;
const COLUNA: Duration = Duration::from_millis(150);
const CHECAR_FOCO: Duration = Duration::from_millis(100);
const CHECAR_REGISTRO: Duration = Duration::from_secs(1);
const TENTAR_MIC_DE_NOVO: Duration = Duration::from_secs(3);
/// Espera a pessoa parar de arrastar antes de gravar a config no disco.
const GRAVAR_DEPOIS: Duration = Duration::from_millis(500);

enum DoMic {
    Quadro(audio::Quadro),
    Erro(String),
}

/// Roda até receber `Comando::Sair`. Solta a tecla do LoL ao sair, sempre.
pub fn rodar(estado: Estado, comandos: Receiver<Comando>) {
    let eventos: Rc<RefCell<VecDeque<EventoTecla>>> = Rc::default();
    let fila = eventos.clone();
    let escuta = match Escuta::criar(Box::new(move |ev| fila.borrow_mut().push_back(ev))) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("escuta de teclas: {e}");
            return;
        }
    };
    let acordador = escuta.acordador();
    estado.definir_acordar_motor(std::sync::Arc::new(move || acordador.acordar()));

    let mut m = MotorVivo::new(estado.clone());
    m.atualizar_microfones();
    loop {
        let espera = if m.mic.is_some() || m.motor.teste_agendado() {
            10
        } else {
            100
        };
        if !teclas::esperar(espera) {
            break;
        }
        let agora = m.inicio.elapsed();
        let mut sair = false;
        for c in comandos.try_iter() {
            if c == Comando::Sair {
                sair = true;
            } else {
                m.comando(c);
            }
        }
        if sair {
            break;
        }
        let pendentes: Vec<_> = eventos.borrow_mut().drain(..).collect();
        for ev in pendentes {
            m.tecla(ev);
        }
        m.audio(agora);
        let acao = m.motor.tique(agora);
        m.aplicar(acao);
        m.periodico(&escuta);
        m.publicar();
    }
    let acao = m.motor.soltar_tudo();
    m.aplicar(acao);
    m.publicar();
    if m.gravar_em.is_some() {
        m.aplicada.salvar();
    }
}

struct MotorVivo {
    estado: Estado,
    motor: Motor,
    aplicada: Config,
    inicio: Instant,
    mic: Option<audio::Microfone>,
    rx_mic: Receiver<DoMic>,
    tx_mic: mpsc::Sender<DoMic>,
    proxima_tentativa: Instant,
    erro_mic: Option<String>,
    envio_recusado: bool,
    capturando: Option<Alvo>,
    teste_em: Option<Instant>,
    coluna_ini: Instant,
    coluna_max: f32,
    historico: VecDeque<f32>,
    ultimo_foco: Instant,
    ultimo_registro: Instant,
    lol_na_frente: bool,
    microfones: Vec<String>,
    /// O que foi publicado da última vez, para só avisar quando muda.
    publicado: Option<(bool, bool, bool, Option<String>, bool)>,
    nivel_mudou: bool,
    /// Config mudou e ainda não foi gravada.
    gravar_em: Option<Instant>,
}

impl MotorVivo {
    fn new(estado: Estado) -> Self {
        let cfg = estado.dados().config.clone();
        let (tx_mic, rx_mic) = mpsc::channel();
        let agora = Instant::now();
        Self {
            motor: Motor::new(cfg.modo, cfg.so_no_lol, cfg.voz),
            aplicada: cfg,
            estado,
            inicio: agora,
            mic: None,
            rx_mic,
            tx_mic,
            proxima_tentativa: agora,
            erro_mic: None,
            envio_recusado: false,
            capturando: None,
            teste_em: None,
            coluna_ini: agora,
            coluna_max: DB_MIN,
            historico: VecDeque::from(vec![DB_MIN; COLUNAS_MEDIDOR]),
            ultimo_foco: agora.checked_sub(CHECAR_FOCO).unwrap_or(agora),
            ultimo_registro: agora,
            lol_na_frente: false,
            microfones: Vec::new(),
            publicado: None,
            nivel_mudou: false,
            gravar_em: None,
        }
    }

    fn atualizar_microfones(&mut self) {
        self.microfones = audio::listar();
        self.estado.dados().vivo.microfones = self.microfones.clone();
    }

    fn comando(&mut self, c: Comando) {
        match c {
            Comando::ConfigMudou => self.aplicar_config(),
            Comando::Capturar(alvo) => self.capturando = Some(alvo),
            Comando::CancelarCaptura => self.capturando = None,
            Comando::Testar => {
                self.motor.agendar_teste(self.inicio.elapsed());
                self.teste_em = Some(Instant::now() + nucleo::ESPERA_TESTE);
            }
            Comando::Sair => {}
        }
        self.nivel_mudou = true;
    }

    fn aplicar_config(&mut self) {
        let nova = self.estado.dados().config.clone();
        let velha = std::mem::replace(&mut self.aplicada, nova.clone());
        if nova == velha {
            return;
        }
        if nova.tecla_lol != velha.tecla_lol && self.motor.tecla_apertada() {
            // Solta a tecla antiga antes de trocar.
            teclas::enviar(velha.tecla_lol, false);
            let _ = self.motor.soltar_tudo();
        }
        let a = self.motor.mudar_modo(nova.modo);
        self.aplicar(a);
        let a = self.motor.mudar_so_no_lol(nova.so_no_lol);
        self.aplicar(a);
        self.motor.mudar_ajustes_voz(nova.voz);
        if nova.microfone != velha.microfone || nova.voz.filtro != velha.voz.filtro {
            self.mic = None; // reabre com o aparelho/filtro novo
            self.proxima_tentativa = Instant::now();
        }
        if nova.iniciar_com_windows != velha.iniciar_com_windows {
            sistema::definir_iniciar_com_windows(nova.iniciar_com_windows);
        }
        crate::estado::guardar_tecla_lol(nova.tecla_lol);
        self.gravar_em = Some(Instant::now() + GRAVAR_DEPOIS);
    }

    fn tecla(&mut self, ev: EventoTecla) {
        let (t, desceu) = match ev {
            EventoTecla::Desceu(t) => (t, true),
            EventoTecla::Subiu(t) => (t, false),
        };
        // A nossa própria tecla do LoL voltando pela escuta.
        if t.mesma(&self.aplicada.tecla_lol) && self.capturando != Some(Alvo::Lol) {
            return;
        }
        if let Some(alvo) = self.capturando {
            if desceu {
                self.capturar(alvo, t);
            }
            return;
        }
        if !t.mesma(&self.aplicada.tecla_sua) {
            return;
        }
        let antes = self.motor.quer_falar();
        let acao = if desceu {
            self.motor.tecla_desceu()
        } else {
            self.motor.tecla_subiu()
        };
        self.aplicar(acao);
        let depois = self.motor.quer_falar();
        let modo_com_som = matches!(self.motor.modo(), Modo::Alternar | Modo::SempreAberto);
        if self.aplicada.som && modo_com_som && antes != depois {
            som::tocar(depois);
        }
    }

    fn capturar(&mut self, alvo: Alvo, t: Tecla) {
        if matches!(t, Tecla::Teclado { vk: ESC, .. }) {
            self.capturando = None;
            return;
        }
        let outra = match alvo {
            Alvo::Sua => self.aplicada.tecla_lol,
            Alvo::Lol => self.aplicada.tecla_sua,
        };
        if !t.pode_ser_escolhida() || t.mesma(&outra) {
            return; // ignora e continua esperando
        }
        self.capturando = None;
        self.estado.mudar_config(|c| match alvo {
            Alvo::Sua => c.tecla_sua = t,
            Alvo::Lol => c.tecla_lol = t,
        });
        // A config chega pelo comando; aplicar já para não perder a próxima tecla.
        self.aplicar_config();
    }

    fn audio(&mut self, agora: Duration) {
        let precisa = self.aplicada.modo == Modo::Voz;
        if !precisa {
            if self.mic.take().is_some() {
                self.erro_mic = None;
                self.historico.iter_mut().for_each(|v| *v = DB_MIN);
                self.nivel_mudou = true;
            }
            return;
        }
        if self.mic.is_none() && Instant::now() >= self.proxima_tentativa {
            self.abrir_mic();
        }
        let msgs: Vec<_> = self.rx_mic.try_iter().collect();
        for msg in msgs {
            match msg {
                DoMic::Quadro(q) => {
                    let a = self.motor.nivel(q.db, q.chance_voz, agora);
                    self.aplicar(a);
                    self.coluna_max = self.coluna_max.max(q.db);
                }
                DoMic::Erro(e) => {
                    self.mic = None;
                    self.erro_mic = Some(e);
                    self.proxima_tentativa = Instant::now() + TENTAR_MIC_DE_NOVO;
                }
            }
        }
        if self.coluna_ini.elapsed() >= COLUNA {
            self.coluna_ini = Instant::now();
            let v = if self.mic.is_some() {
                self.coluna_max.max(DB_MIN)
            } else {
                DB_MIN
            };
            self.historico.pop_front();
            self.historico.push_back(v);
            self.coluna_max = DB_MIN;
            self.nivel_mudou = true;
        }
    }

    fn abrir_mic(&mut self) {
        let tx = self.tx_mic.clone();
        let tx_erro = self.tx_mic.clone();
        match audio::abrir(
            self.aplicada.microfone.as_deref(),
            self.aplicada.voz.filtro,
            move |q| {
                let _ = tx.send(DoMic::Quadro(q));
            },
            move |e| {
                let _ = tx_erro.send(DoMic::Erro(e));
            },
        ) {
            Ok(mic) => {
                self.erro_mic = None;
                self.estado.dados().vivo.nome_mic = Some(mic.nome().to_owned());
                self.mic = Some(mic);
            }
            Err(e) => {
                self.erro_mic = Some(e.to_string());
                self.proxima_tentativa = Instant::now() + TENTAR_MIC_DE_NOVO;
                self.atualizar_microfones();
            }
        }
        self.nivel_mudou = true;
    }

    fn aplicar(&mut self, acao: Option<Acao>) {
        let Some(a) = acao else { return };
        let ok = teclas::enviar(self.aplicada.tecla_lol, a == Acao::Apertar);
        self.envio_recusado = !ok;
        if a == Acao::Soltar && self.teste_em.is_some_and(|t| Instant::now() >= t) {
            self.teste_em = None;
        }
    }

    fn periodico(&mut self, escuta: &Escuta) {
        if self.gravar_em.is_some_and(|t| Instant::now() >= t) {
            self.gravar_em = None;
            self.aplicada.salvar();
        }
        if self.ultimo_foco.elapsed() >= CHECAR_FOCO {
            self.ultimo_foco = Instant::now();
            let frente = teclas::lol_na_frente();
            if frente != self.lol_na_frente {
                self.lol_na_frente = frente;
                let a = self.motor.foco_lol(frente);
                self.aplicar(a);
            }
        }
        if self.ultimo_registro.elapsed() >= CHECAR_REGISTRO {
            self.ultimo_registro = Instant::now();
            escuta.conferir_registro();
        }
        if self.teste_em.is_some() && !self.motor.teste_agendado() {
            self.teste_em = None;
        }
    }

    fn publicar(&mut self) {
        let chave = (
            self.motor.tecla_apertada(),
            self.motor.quer_falar(),
            self.lol_na_frente,
            self.erro_mic.clone(),
            self.envio_recusado,
        );
        let mudou = self.publicado.as_ref() != Some(&chave);
        if !mudou && !self.nivel_mudou {
            return;
        }
        {
            let mut d = self.estado.dados();
            let v = &mut d.vivo;
            v.apertada = chave.0;
            v.quer_falar = chave.1;
            v.lol_na_frente = chave.2;
            v.erro_mic = chave.3.clone();
            v.envio_recusado = chave.4;
            v.historico = self.historico.clone();
            v.capturando = self.capturando;
            v.teste_em = self.teste_em;
        }
        self.publicado = Some(chave);
        self.nivel_mudou = false;
        self.estado.avisar_mudanca(mudou);
    }
}
