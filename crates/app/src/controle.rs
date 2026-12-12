//! Sinais entre a bandeja e a janela (mesma thread, mas laços diferentes).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

static PEDIU_ABRIR: AtomicBool = AtomicBool::new(false);
static PEDIU_FECHAR: AtomicBool = AtomicBool::new(false);
static SAIR: AtomicBool = AtomicBool::new(false);
static ABERTA: AtomicBool = AtomicBool::new(false);
static FECHOU_POR_FOCO: Mutex<Option<Instant>> = Mutex::new(None);

/// Clique no ícone: abre se fechada, fecha se aberta.
pub fn alternar_janela() {
    if ABERTA.load(Relaxed) {
        PEDIU_FECHAR.store(true, Relaxed);
        return;
    }
    // O clique no ícone tira o foco da janela, que fecha sozinha um instante
    // antes do clique chegar. Sem isto, o mesmo clique a reabriria.
    let recente = FECHOU_POR_FOCO
        .lock()
        .ok()
        .and_then(|g| *g)
        .is_some_and(|t| t.elapsed() < Duration::from_millis(400));
    if !recente {
        PEDIU_ABRIR.store(true, Relaxed);
    }
}

pub fn pedir_abrir() {
    if ABERTA.load(Relaxed) {
        PEDIU_ABRIR.store(true, Relaxed); // a janela aberta traz-se para frente
    } else {
        PEDIU_ABRIR.store(true, Relaxed);
    }
}

pub fn pedir_sair() {
    SAIR.store(true, Relaxed);
    PEDIU_FECHAR.store(true, Relaxed);
}

pub fn sair() -> bool {
    SAIR.load(Relaxed)
}

pub fn pegar_pedido_abrir() -> bool {
    PEDIU_ABRIR.swap(false, Relaxed)
}

pub fn pegar_pedido_fechar() -> bool {
    PEDIU_FECHAR.swap(false, Relaxed)
}

pub fn marcar_aberta(aberta: bool) {
    ABERTA.store(aberta, Relaxed);
}

pub fn marcar_fechou_por_foco() {
    if let Ok(mut g) = FECHOU_POR_FOCO.lock() {
        *g = Some(Instant::now());
    }
}
