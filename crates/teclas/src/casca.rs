//! Fora do Windows: nada acontece, mas tudo compila.

use crate::{EventoTecla, Tecla};

pub(crate) fn nome_do_sistema(_scan: u16, _estendida: bool) -> Option<String> {
    None
}

/// Sem Windows, ninguém ouve tecla nenhuma.
#[derive(Debug)]
pub struct Escuta;

impl Escuta {
    pub fn criar(_ao_evento: Box<dyn FnMut(EventoTecla)>) -> Result<Self, String> {
        Ok(Escuta)
    }

    pub fn conferir_registro(&self) {}

    pub fn acordador(&self) -> Acordador {
        Acordador
    }
}

/// Acorda a thread da escuta a partir de outra thread.
#[derive(Debug, Clone, Copy)]
pub struct Acordador;

impl Acordador {
    pub fn acordar(&self) {}
}

pub fn esperar(ms: u32) -> bool {
    std::thread::sleep(std::time::Duration::from_millis(u64::from(ms)));
    true
}

pub fn enviar(_tecla: Tecla, _apertar: bool) -> bool {
    true
}

pub fn lol_na_frente() -> bool {
    false
}
