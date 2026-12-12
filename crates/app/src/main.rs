//! League to Talk: segura a tecla de "apertar para falar" do LoL por você.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Fora do Windows (só para testes) parte do código fica sem uso.
#![cfg_attr(not(windows), allow(dead_code))]

mod bandeja;
mod config;
mod controle;
mod estado;
mod icone;
mod motor;
mod sistema;
mod som;
mod ui;

use estado::{Comando, Estado};
use std::sync::mpsc;

fn main() {
    let sair = std::env::args().any(|a| a == "--sair");
    if !sistema::primeira_copia(sair) || sair {
        return; // a outra cópia abre a janela dela (ou sai)
    }
    let so_bandeja = std::env::args().any(|a| a == "--bandeja");
    let mut config = config::Config::carregar();
    sistema::migrar_inicio_antigo();
    // O registro do Windows manda: a pessoa pode ter tirado pelo Gerenciador de Tarefas.
    config.iniciar_com_windows = sistema::iniciar_com_windows();

    let (tx, rx) = mpsc::channel();
    let estado = Estado::new(config, tx);
    soltar_no_panico();
    let estado_motor = estado.clone();
    let motor = std::thread::Builder::new()
        .name("motor".into())
        .spawn(move || motor::rodar(estado_motor, rx))
        .expect("thread do motor");

    bandeja::rodar(estado.clone(), !so_bandeja);

    // Sair: o motor solta a tecla do LoL antes de terminar.
    estado.mandar(Comando::Sair);
    let _ = motor.join();
}

/// Se algo der muito errado, a tecla do LoL não pode ficar presa: o LoL
/// continuaria transmitindo a sua voz. O gancho roda antes do programa abortar.
/// Não pega cadeado nenhum: a thread em pânico pode estar segurando um.
fn soltar_no_panico() {
    let anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(tecla) = estado::tecla_lol_atual() {
            teclas::enviar(tecla, false);
        }
        anterior(info);
    }));
}
