//! Desenhos que explicam sem texto: feitos à mão com formas simples, nas
//! cores do tema. Os que se mexem usam `tempo` (segundos desde que a tela abriu).

use super::componentes::{Icone, icone, tecla_desenhada};
use super::tema::*;
use egui::{Align2, Color32, CornerRadius, Pos2, Rect, Stroke, Ui, pos2, vec2};
use nucleo::Modo;

/// Uma volta do diagrama dos modos, em segundos.
const VOLTA: f32 = 4.0;

/// Trechos (início, fim) de 0 a 1 na linha do tempo.
type Trechos = &'static [(f32, f32)];

/// Para cada modo: quando a sua tecla está apertada (ou você fala, no modo voz)
/// e quando o microfone fica aberto.
fn roteiro(m: Modo) -> (Trechos, Trechos) {
    match m {
        Modo::Alternar => (&[(0.14, 0.19), (0.62, 0.67)], &[(0.16, 0.64)]),
        Modo::SegurarParaCalar => (&[(0.38, 0.66)], &[(0.0, 0.38), (0.66, 1.0)]),
        Modo::SempreAberto => (&[(0.42, 0.47), (0.74, 0.79)], &[(0.0, 0.44), (0.76, 1.0)]),
        Modo::Voz => (&[(0.12, 0.36), (0.58, 0.8)], &[(0.12, 0.44), (0.58, 0.88)]),
    }
}

fn dentro(t: f32, trechos: Trechos) -> bool {
    trechos.iter().any(|&(a, b)| t >= a && t <= b)
}

/// Diagrama de um modo: em cima a sua tecla (ou a sua voz), embaixo o microfone.
/// Uma linha corre da esquerda para a direita e o ícone do microfone acende
/// quando ele está aberto naquele instante.
pub fn diagrama_modo(ui: &Ui, r: Rect, m: Modo, tempo: f32, sobre_roxo: bool) {
    let (cima, baixo) = roteiro(m);
    let p = ui.painter();
    let trilho = if sobre_roxo {
        Color32::from_white_alpha(90)
    } else {
        ROXO_PALIDO
    };
    let tecla = if sobre_roxo { TEXTO } else { ESCURO };
    let aberto = if sobre_roxo { TEXTO } else { ROXO };
    let col_ic = 22.0;
    let x0 = r.min.x + col_ic + 6.0;
    let x1 = r.max.x - 2.0;
    let x_de = |t: f32| x0 + (x1 - x0) * t;
    let y_cima = r.min.y + r.height() * 0.28;
    let y_baixo = r.min.y + r.height() * 0.74;
    let agora = (tempo % VOLTA) / VOLTA;

    // Linha de cima: a sua tecla (pílulas) ou a sua voz (ondinha).
    let ic_cima = if m == Modo::Voz {
        Icone::Onda
    } else {
        Icone::Clique
    };
    let ativo_cima = dentro(agora, cima);
    icone(
        ui,
        ic_cima,
        pos2(r.min.x + col_ic / 2.0, y_cima),
        14.0,
        if ativo_cima { tecla } else { TEXTO_CLARO_2 },
    );
    p.line_segment(
        [pos2(x0, y_cima), pos2(x1, y_cima)],
        Stroke::new(2.0, trilho),
    );
    for &(a, b) in cima {
        if m == Modo::Voz {
            // Ondinha: barrinhas de alturas diferentes.
            let n = ((b - a) * 60.0) as usize;
            for i in 0..n {
                let x = x_de(a + (b - a) * (i as f32 + 0.5) / n as f32);
                let h = 3.0 + 5.0 * ((i as f32 * 1.7).sin().abs());
                p.line_segment(
                    [pos2(x, y_cima - h), pos2(x, y_cima + h)],
                    Stroke::new(2.0, tecla),
                );
            }
        } else {
            let rr = Rect::from_min_max(
                pos2(x_de(a), y_cima - 5.0),
                pos2(x_de(b).max(x_de(a) + 8.0), y_cima + 5.0),
            );
            p.rect_filled(rr, CornerRadius::same(255), tecla);
        }
    }

    // Linha de baixo: o microfone.
    let ativo = dentro(agora, baixo);
    let c_mic = pos2(r.min.x + col_ic / 2.0, y_baixo);
    p.circle_filled(c_mic, 10.0, if ativo { aberto } else { trilho });
    let cor_ic = if ativo {
        if sobre_roxo { ROXO } else { TEXTO }
    } else {
        TEXTO_CLARO_2
    };
    icone(
        ui,
        if ativo {
            Icone::Microfone
        } else {
            Icone::MicrofoneOff
        },
        c_mic,
        12.0,
        cor_ic,
    );
    p.line_segment(
        [pos2(x0, y_baixo), pos2(x1, y_baixo)],
        Stroke::new(2.0, trilho),
    );
    for &(a, b) in baixo {
        let rr = Rect::from_min_max(pos2(x_de(a), y_baixo - 4.0), pos2(x_de(b), y_baixo + 4.0));
        p.rect_filled(rr, CornerRadius::same(255), aberto);
    }

    // A linha do "agora".
    let x = x_de(agora);
    p.line_segment(
        [pos2(x, r.min.y + 2.0), pos2(x, r.max.y - 2.0)],
        Stroke::new(1.5, Color32::from_black_alpha(110)),
    );
}

/// Você → app → LoL → time. Um pontinho roxo corre pelas setas.
pub fn fluxo(ui: &Ui, r: Rect, sua: &str, ic_sua: Icone, lol: &str, tempo: f32) {
    let p = ui.painter();
    let n = 4;
    let lado = 58.0;
    let vao = (r.width() - lado * n as f32) / (n as f32 - 1.0);
    let centros: Vec<Pos2> = (0..n)
        .map(|i| {
            pos2(
                r.min.x + lado / 2.0 + i as f32 * (lado + vao),
                r.center().y - 10.0,
            )
        })
        .collect();
    // Onde está o pontinho: 0..3 ao longo das três setas, com uma pausa no fim.
    let volta = 3.2;
    let fase = (tempo % volta) / volta * 3.6;
    let aceso = |i: usize| fase >= i as f32 - 0.15 && fase < 3.6;

    // Setas.
    for i in 0..n - 1 {
        let a = pos2(centros[i].x + lado / 2.0 + 4.0, centros[i].y);
        let b = pos2(centros[i + 1].x - lado / 2.0 - 4.0, centros[i].y);
        let cor = if fase > i as f32 + 1.0 {
            ROXO
        } else {
            CINZA_FORTE
        };
        p.line_segment([a, b], Stroke::new(2.0, cor));
        p.line_segment([b, pos2(b.x - 5.0, b.y - 4.0)], Stroke::new(2.0, cor));
        p.line_segment([b, pos2(b.x - 5.0, b.y + 4.0)], Stroke::new(2.0, cor));
        if fase >= i as f32 && fase < i as f32 + 1.0 {
            let t = fase - i as f32;
            p.circle_filled(a.lerp(b, t), 5.0, ROXO);
        }
    }

    // 1. A sua tecla.
    let r1 = Rect::from_center_size(centros[0], vec2(lado, 52.0));
    tecla_desenhada(
        ui,
        r1,
        sua,
        Some(ic_sua),
        if aceso(0) { ROXO } else { BRANCO },
        TEXTO,
    );
    // 2. O app.
    p.circle_filled(centros[1], 26.0, if aceso(1) { ROXO } else { ESCURO });
    icone(
        ui,
        Icone::Microfone,
        centros[1],
        22.0,
        if aceso(1) { TEXTO } else { TEXTO_CLARO },
    );
    // 3. A tecla do LoL.
    let r3 = Rect::from_center_size(centros[2], vec2(lado, 52.0));
    tecla_desenhada(
        ui,
        r3,
        lol,
        Some(Icone::Controle),
        if aceso(2) { ROXO } else { BRANCO },
        TEXTO,
    );
    // 4. O time ouvindo: balão com ondas.
    let c4 = centros[3];
    let cor4 = if aceso(3) { ROXO } else { CINZA };
    p.rect_filled(
        Rect::from_center_size(c4, vec2(lado, 44.0)),
        CornerRadius::same(16),
        cor4,
    );
    p.add(egui::Shape::convex_polygon(
        vec![
            pos2(c4.x - 12.0, c4.y + 20.0),
            pos2(c4.x - 2.0, c4.y + 20.0),
            pos2(c4.x - 14.0, c4.y + 30.0),
        ],
        cor4,
        Stroke::NONE,
    ));
    icone(ui, Icone::Som, c4, 22.0, TEXTO);

    for (i, rotulo) in ["você", "League to Talk", "LoL", "time"].iter().enumerate() {
        p.text(
            pos2(centros[i].x, r.max.y - 6.0),
            Align2::CENTER_BOTTOM,
            *rotulo,
            fonte(12.0),
            TEXTO_CLARO_2,
        );
    }
}

/// A barra de tarefas do Windows com o nosso ícone destacado e uma seta.
pub fn bandeja(ui: &Ui, r: Rect, tempo: f32) {
    let p = ui.painter();
    let barra = Rect::from_min_max(pos2(r.min.x, r.max.y - 48.0), r.max);
    p.rect_filled(
        barra,
        CornerRadius::same(14),
        Color32::from_rgb(0x20, 0x20, 0x24),
    );
    let y = barra.center().y;
    // Relógio na direita, ícones à esquerda dele.
    p.text(
        pos2(barra.max.x - 14.0, y - 7.0),
        Align2::RIGHT_CENTER,
        "21:40",
        fonte_media(12.0),
        TEXTO_CLARO,
    );
    p.text(
        pos2(barra.max.x - 14.0, y + 8.0),
        Align2::RIGHT_CENTER,
        "12/12",
        fonte(11.0),
        TEXTO_CLARO_2,
    );
    let mut x = barra.max.x - 72.0;
    for ic in [Icone::Som, Icone::Monitor] {
        icone(ui, ic, pos2(x, y), 16.0, TEXTO_CLARO_2);
        x -= 28.0;
    }
    // O nosso ícone, pulsando de leve.
    let c = pos2(x - 4.0, y);
    let pulso = 0.5 + 0.5 * (tempo * 3.0).sin();
    p.circle_filled(c, 16.0 + 3.0 * pulso, ROXO.gamma_multiply(0.25));
    p.circle_filled(c, 13.0, ROXO);
    icone(ui, Icone::Microfone, c, 15.0, TEXTO);
    // Mais ícones apagados à esquerda, como a bandeja de verdade.
    for i in 0..3 {
        p.circle_filled(
            pos2(c.x - 34.0 - i as f32 * 26.0, y),
            7.0,
            Color32::from_white_alpha(40),
        );
    }
    // Seta apontando, que sobe e desce.
    let dy = 4.0 * (tempo * 2.4).sin();
    let ponta = pos2(c.x, barra.min.y - 10.0 + dy);
    p.line_segment(
        [pos2(ponta.x, ponta.y - 34.0), ponta],
        Stroke::new(2.5, TEXTO),
    );
    p.line_segment(
        [ponta, pos2(ponta.x - 7.0, ponta.y - 8.0)],
        Stroke::new(2.5, TEXTO),
    );
    p.line_segment(
        [ponta, pos2(ponta.x + 7.0, ponta.y - 8.0)],
        Stroke::new(2.5, TEXTO),
    );
}

/// Fundo de blocos roxos da tela de abertura do print.
pub fn mosaico(ui: &Ui, r: Rect) {
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(CANTO_CARD as u8), ROXO);
    let tons = [
        ROXO_MEDIO,
        Color32::from_rgb(0xAA, 0x7D, 0xCE),
        Color32::from_rgb(0xC7, 0x9A, 0xF0),
        ROXO_CLARO,
    ];
    // Posições fixas (frações do card), parecidas com as do print.
    let blocos: [(f32, f32, f32, f32, usize); 7] = [
        (0.0, 0.0, 0.45, 0.22, 0),
        (0.45, 0.0, 0.25, 0.42, 1),
        (0.70, 0.08, 0.30, 0.20, 2),
        (0.10, 0.22, 0.35, 0.16, 2),
        (0.0, 0.38, 0.22, 0.14, 1),
        (0.62, 0.42, 0.38, 0.12, 0),
        (0.22, 0.42, 0.30, 0.10, 3),
    ];
    let clip = p.with_clip_rect(r.shrink(0.5));
    for (x, y, w, h, t) in blocos {
        let b = Rect::from_min_size(
            pos2(r.min.x + x * r.width(), r.min.y + y * r.height()),
            vec2(w * r.width(), h * r.height()),
        );
        clip.rect_filled(b, 0.0, tons[t].gamma_multiply(0.8));
    }
}

/// Texto grande com fundo destacado por linha (o "Improve your team efficiency." do print).
pub fn manchete(ui: &Ui, canto: Pos2, linhas: &[&str], tamanho: f32) -> f32 {
    let p = ui.painter();
    let mut y = canto.y;
    for l in linhas {
        let gal = p.layout_no_wrap((*l).to_owned(), fonte_forte(tamanho), TEXTO);
        let fundo = Rect::from_min_size(pos2(canto.x - 6.0, y - 2.0), gal.size() + vec2(12.0, 4.0));
        p.rect_filled(fundo, 0.0, ROXO_CLARO.gamma_multiply(0.85));
        let h = gal.size().y;
        p.galley(pos2(canto.x, y), gal, TEXTO);
        y += h + 4.0;
    }
    y - canto.y
}
