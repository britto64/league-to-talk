//! Protótipo da Fase 0: enquanto o Mouse 4 está apertado e o LoL está na
//! frente, a F13 fica apertada. Anota tudo na saída.

use std::io::Write;
use std::time::Instant;
use teclas::{Escuta, EventoTecla, Tecla, enviar, esperar, lol_na_frente};

fn main() {
    let inicio = Instant::now();
    let log = move |m: String| {
        println!("{:9.1} ms  {m}", inicio.elapsed().as_secs_f64() * 1000.0);
        let _ = std::io::stdout().flush();
    };
    let log2 = log;
    let escuta = Escuta::criar(Box::new(move |ev| {
        log2(format!("escuta {ev:?}"));
        let na_frente = lol_na_frente();
        match ev {
            EventoTecla::Desceu(t) if t.mesma(&Tecla::MOUSE4) && na_frente => {
                log2(format!("F13 desce: enviado={}", enviar(Tecla::F13, true)));
            }
            EventoTecla::Subiu(t) if t.mesma(&Tecla::MOUSE4) => {
                log2(format!("F13 sobe: enviado={}", enviar(Tecla::F13, false)));
            }
            _ => {}
        }
    }))
    .expect("escuta");
    log("pronto".into());
    let segundos: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(20);
    while inicio.elapsed().as_secs() < segundos && esperar(100) {
        escuta.conferir_registro();
    }
    enviar(Tecla::F13, false);
    log(format!("fim; lol_na_frente={}", lol_na_frente()));
}
