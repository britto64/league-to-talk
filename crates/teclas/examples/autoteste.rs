//! Autoteste para rodar no Wine: envia teclas e botões e confere se a escuta
//! recebe cada um, na ordem certa. Rode com VOZLOL_ACEITAR_INJETADO=1.

use std::sync::mpsc;
use std::time::{Duration, Instant};
use teclas::{Escuta, EventoTecla, Tecla, enviar, esperar};

fn main() {
    let (tx, rx) = mpsc::channel();
    let (tx_pronto, rx_pronto) = mpsc::channel();
    std::thread::spawn(move || {
        let escuta = Escuta::criar(Box::new(move |ev| {
            let _ = tx.send((Instant::now(), ev));
        }))
        .expect("criar escuta");
        tx_pronto.send(escuta.acordador()).unwrap();
        let fim = Instant::now() + Duration::from_secs(5);
        while Instant::now() < fim && esperar(50) {
            escuta.conferir_registro();
        }
    });
    let _acordador = rx_pronto.recv().unwrap();
    std::thread::sleep(Duration::from_millis(200));

    let v = Tecla::Teclado {
        scan: 0x2F,
        estendida: false,
        vk: 0x56,
    };
    let seta = Tecla::Teclado {
        scan: 0x48,
        estendida: true,
        vk: 0x26,
    };
    let roteiro = [
        (Tecla::F13, true),
        (Tecla::F13, false),
        (v, true),
        (v, false),
        (seta, true),
        (seta, false),
        (Tecla::MOUSE4, true),
        (Tecla::MOUSE4, false),
        (Tecla::Mouse(5), true),
        (Tecla::Mouse(5), false),
    ];
    let mut falhas = 0;
    for (tecla, apertar) in roteiro {
        let enviado = Instant::now();
        let aceito = enviar(tecla, apertar);
        let esperado = if apertar {
            EventoTecla::Desceu(tecla)
        } else {
            EventoTecla::Subiu(tecla)
        };
        let recebido = rx.recv_timeout(Duration::from_millis(500));
        let ok = match recebido {
            Ok((quando, ev)) => {
                let igual = match (ev, esperado) {
                    (EventoTecla::Desceu(a), EventoTecla::Desceu(b))
                    | (EventoTecla::Subiu(a), EventoTecla::Subiu(b)) => a.mesma(&b),
                    _ => false,
                };
                println!(
                    "{} {:<8} {:<6} enviado={aceito} recebido={ev:?} em {:.1} ms",
                    if igual { "OK  " } else { "ERRO" },
                    tecla.nome(),
                    if apertar { "desce" } else { "sobe" },
                    (quando - enviado).as_secs_f64() * 1000.0
                );
                igual
            }
            Err(_) => {
                println!(
                    "ERRO {:<8} {:<6} enviado={aceito} nada recebido",
                    tecla.nome(),
                    if apertar { "desce" } else { "sobe" }
                );
                false
            }
        };
        if !ok {
            falhas += 1;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    // Clique esquerdo nunca é enviado.
    assert!(!enviar(Tecla::Mouse(1), true));
    println!("lol_na_frente = {}", teclas::lol_na_frente());
    println!("{} de {} certos", roteiro.len() - falhas, roteiro.len());
    std::process::exit(i32::from(falhas > 0));
}
