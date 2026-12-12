//! Mostra a distribuição da chance de voz nos quadros acima de -38 dB.
fn main() {
    let caminho = std::env::args().nth(1).unwrap();
    let mut r = hound::WavReader::open(&caminho).unwrap();
    let sr = r.spec().sample_rate;
    let max = (1_i64 << (r.spec().bits_per_sample - 1)) as f32;
    let s: Vec<f32> = r
        .samples::<i32>()
        .map(|x| x.unwrap() as f32 / max)
        .collect();
    let mut p = audio::Processador::new(sr, true);
    let mut v = Vec::new();
    let mut media = 0.0f32;
    p.alimentar(&s, |q| {
        let c = q.chance_voz.unwrap();
        media = 0.7 * media + 0.3 * c;
        if q.db > -38.0 {
            v.push((c, media));
        }
    });
    for (nome, idx) in [("bruta", 0), ("media", 1)] {
        let mut c: Vec<f32> = v.iter().map(|t| if idx == 0 { t.0 } else { t.1 }).collect();
        c.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let q = |f: f32| c[((c.len() - 1) as f32 * f) as usize];
        let acima = |l: f32| 100.0 * c.iter().filter(|x| **x >= l).count() as f32 / c.len() as f32;
        println!(
            "{caminho} {nome}: n={} p10={:.2} p50={:.2} p90={:.2} >=0.5:{:.0}% >=0.3:{:.0}%",
            c.len(),
            q(0.1),
            q(0.5),
            q(0.9),
            acima(0.5),
            acima(0.3)
        );
    }
}
