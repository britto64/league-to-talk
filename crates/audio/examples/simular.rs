//! Passa um .wav pelo detector e mostra quando o microfone abriria e fecharia.
//!
//! cargo run -p audio --example simular -- arquivo.wav [limite_db] [sem-filtro]

use audio::Processador;
use nucleo::{Acao, AjustesVoz, Modo, Motor};
use std::time::Duration;

fn main() {
    let mut args = std::env::args().skip(1);
    let caminho = args
        .next()
        .expect("uso: simular arquivo.wav [limite_db] [sem-filtro]");
    let limite_db: f32 = args
        .next()
        .map_or(-38.0, |v| v.parse().expect("limite em dB"));
    let filtro = args.next().as_deref() != Some("sem-filtro");

    let mut leitor = hound::WavReader::open(&caminho).expect("abrir wav");
    let spec = leitor.spec();
    let canais = usize::from(spec.channels);
    let amostras: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => leitor.samples::<f32>().map(Result::unwrap).collect(),
        hound::SampleFormat::Int => {
            let max = (1_i64 << (spec.bits_per_sample - 1)) as f32;
            leitor
                .samples::<i32>()
                .map(|s| s.unwrap() as f32 / max)
                .collect()
        }
    };
    let mono: Vec<f32> = amostras
        .chunks(canais)
        .map(|c| c.iter().sum::<f32>() / canais as f32)
        .collect();

    let ajustes = AjustesVoz {
        limite_db,
        filtro,
        ..AjustesVoz::default()
    };
    let mut motor = Motor::new(Modo::Voz, false, ajustes);
    let mut proc = Processador::new(spec.sample_rate, filtro);
    let mut t = Duration::ZERO;
    let mut aberto_desde = None;
    let mut total_aberto = Duration::ZERO;
    let mut aberturas = 0;
    let mut pico = f32::MIN;
    proc.alimentar(&mono, |q| {
        pico = pico.max(q.db);
        match motor.nivel(q.db, q.chance_voz, t) {
            Some(Acao::Apertar) => {
                aberturas += 1;
                aberto_desde = Some(t);
            }
            Some(Acao::Soltar) => {
                let ini = aberto_desde.take().unwrap_or(t);
                total_aberto += t - ini;
                println!(
                    "  fala {:>6.2} s → {:>6.2} s",
                    ini.as_secs_f32(),
                    t.as_secs_f32()
                );
            }
            None => {}
        }
        t += Duration::from_millis(10);
    });
    if let Some(ini) = aberto_desde {
        total_aberto += t - ini;
        println!("  fala {:>6.2} s → fim", ini.as_secs_f32());
    }
    println!(
        "{caminho}: {:.1} s de áudio, abriu {aberturas}x, aberto {:.0}% do tempo, pico {pico:.1} dB (limite {limite_db} dB, filtro {})",
        t.as_secs_f32(),
        100.0 * total_aberto.as_secs_f32() / t.as_secs_f32().max(0.01),
        if filtro { "ligado" } else { "desligado" }
    );
}
