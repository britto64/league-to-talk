//! Peças da tela, desenhadas à mão no estilo do print.

use super::tema::{self, *};
use egui::{
    Align2, Color32, CornerRadius, Id, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
    pos2, vec2,
};

/// Ícones do coolicons (MIT), em branco para poder tingir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icone {
    Microfone,
    MicrofoneOff,
    Alternar,
    Mao,
    Infinito,
    Onda,
    Teclado,
    Mouse,
    Controle,
    Fechar,
    Tocar,
    Som,
    SomOff,
    Ligar,
    Confirmar,
    Ajustes,
    Voltar,
    Avancar,
    Repetir,
    Relogio,
    Clique,
    Monitor,
}

impl Icone {
    fn fonte(self) -> egui::ImageSource<'static> {
        match self {
            Icone::Microfone => egui::include_image!("../../../../assets/icones/microphone.svg"),
            Icone::MicrofoneOff => {
                egui::include_image!("../../../../assets/icones/microphone-off.svg")
            }
            Icone::Alternar => egui::include_image!("../../../../assets/icones/toggle-right.svg"),
            Icone::Mao => egui::include_image!("../../../../assets/icones/hand.svg"),
            Icone::Infinito => egui::include_image!("../../../../assets/icones/infinity.svg"),
            Icone::Onda => egui::include_image!("../../../../assets/icones/waveform.svg"),
            Icone::Teclado => egui::include_image!("../../../../assets/icones/keyboard.svg"),
            Icone::Mouse => egui::include_image!("../../../../assets/icones/mouse.svg"),
            Icone::Controle => egui::include_image!("../../../../assets/icones/gamepad.svg"),
            Icone::Fechar => egui::include_image!("../../../../assets/icones/close.svg"),
            Icone::Tocar => egui::include_image!("../../../../assets/icones/play.svg"),
            Icone::Som => egui::include_image!("../../../../assets/icones/volume-high.svg"),
            Icone::SomOff => egui::include_image!("../../../../assets/icones/volume-off.svg"),
            Icone::Ligar => egui::include_image!("../../../../assets/icones/power.svg"),
            Icone::Confirmar => egui::include_image!("../../../../assets/icones/check.svg"),
            Icone::Ajustes => egui::include_image!("../../../../assets/icones/settings.svg"),
            Icone::Voltar => egui::include_image!("../../../../assets/icones/arrow-left.svg"),
            Icone::Avancar => egui::include_image!("../../../../assets/icones/arrow-right.svg"),
            Icone::Repetir => egui::include_image!("../../../../assets/icones/repeat.svg"),
            Icone::Relogio => egui::include_image!("../../../../assets/icones/timer.svg"),
            Icone::Clique => egui::include_image!("../../../../assets/icones/cursor-click.svg"),
            Icone::Monitor => egui::include_image!("../../../../assets/icones/monitor.svg"),
        }
    }
}

/// Desenha um ícone centrado em `centro`.
pub fn icone(ui: &Ui, ic: Icone, centro: Pos2, lado: f32, cor: Color32) {
    let r = Rect::from_center_size(centro, Vec2::splat(lado));
    egui::Image::new(ic.fonte()).tint(cor).paint_at(ui, r);
}

/// Curva "sai rápido, chega devagar" (ease-out cúbica).
pub fn suave(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Escala de toque: encolhe para 0,96 em 150 ms enquanto pressionado.
pub fn escala_toque(ui: &Ui, resp: &Response) -> f32 {
    let t = ui.ctx().animate_bool_with_time_and_easing(
        resp.id.with("toque"),
        resp.is_pointer_button_down_on(),
        0.15,
        suave,
    );
    1.0 - 0.04 * t
}

fn escalar(r: Rect, s: f32) -> Rect {
    Rect::from_center_size(r.center(), r.size() * s)
}

pub fn misturar(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

/// Botão redondo com ícone (36 px), como os do canto do print.
pub fn botao_redondo(ui: &mut Ui, ic: Icone, fundo: Color32, cor: Color32, dica: &str) -> Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(BOTAO), Sense::click());
    let s = escala_toque(ui, &resp);
    let hover = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let fundo = misturar(fundo, Color32::BLACK, 0.06 * hover);
    ui.painter()
        .circle_filled(r.center(), BOTAO / 2.0 * s, fundo);
    icone(ui, ic, r.center(), ICONE * s, cor);
    resp.on_hover_text(dica)
}

/// Estilo de uma pílula.
#[derive(Debug, Clone, Copy)]
pub struct EstiloPilula {
    pub fundo: Color32,
    pub texto: Color32,
    pub borda: Option<Color32>,
}

impl EstiloPilula {
    pub const CLARA: Self = Self {
        fundo: BRANCO,
        texto: TEXTO,
        borda: Some(TEXTO),
    };
    pub const ESCURA: Self = Self {
        fundo: ESCURO_CHIP,
        texto: TEXTO_CLARO,
        borda: None,
    };
    pub const ROXA: Self = Self {
        fundo: ROXO,
        texto: TEXTO,
        borda: None,
    };
    pub const AVISO: Self = Self {
        fundo: LARANJA_FUNDO,
        texto: LARANJA,
        borda: None,
    };
}

/// Pílula com ícone opcional e texto. `largura_min` mantém a linha estável.
pub fn pilula(
    ui: &mut Ui,
    ic: Option<Icone>,
    texto: &str,
    e: EstiloPilula,
    largura_min: f32,
) -> Response {
    let galeria = ui
        .painter()
        .layout_no_wrap(texto.to_owned(), fonte_media(13.0), e.texto);
    let com_icone = if ic.is_some() { ICONE + 6.0 } else { 0.0 };
    let largura = (galeria.size().x + com_icone + 2.0 * 12.0).max(largura_min);
    let (r, resp) = ui.allocate_exact_size(vec2(largura, PILULA), Sense::click());
    let s = escala_toque(ui, &resp);
    let hover = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let rr = escalar(r, s);
    let fundo = misturar(
        e.fundo,
        if e.fundo == BRANCO {
            ROXO_PALIDO
        } else {
            Color32::WHITE
        },
        0.12 * hover,
    );
    let p = ui.painter();
    p.rect_filled(rr, CornerRadius::same(255), fundo);
    if let Some(b) = e.borda {
        p.rect_stroke(
            rr,
            CornerRadius::same(255),
            Stroke::new(1.0, b),
            StrokeKind::Inside,
        );
    }
    let conteudo = galeria.size().x + com_icone;
    let mut x = rr.center().x - conteudo / 2.0;
    if let Some(ic) = ic {
        icone(
            ui,
            ic,
            pos2(x + ICONE / 2.0, rr.center().y),
            ICONE - 2.0,
            e.texto,
        );
        x += com_icone;
    }
    p.galley(
        pos2(x, rr.center().y - galeria.size().y / 2.0),
        galeria,
        e.texto,
    );
    resp
}

/// Card com a "aba de pasta" do print. Devolve o clique.
pub fn card_modo(
    ui: &mut Ui,
    tamanho: Vec2,
    ic: Icone,
    rotulo: &str,
    selecionado: bool,
) -> Response {
    let (r, resp) = ui.allocate_exact_size(tamanho, Sense::click());
    let t =
        ui.ctx()
            .animate_bool_with_time_and_easing(resp.id.with("sel"), selecionado, 0.25, suave);
    let hover = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let s = escala_toque(ui, &resp);
    let r = escalar(r, s);
    let fundo = misturar(misturar(CINZA, CINZA_FORTE, 0.6 * hover), ROXO, t);

    let aba_alt = 30.0;
    let aba = Rect::from_min_size(r.min, vec2(58.0, aba_alt + CANTO_CARD));
    let corpo = Rect::from_min_max(pos2(r.min.x, r.min.y + aba_alt), r.max);
    let p = ui.painter();
    // A aba (cantos de cima redondos) e o corpo (canto de cima à esquerda reto, encaixa na aba).
    p.rect_filled(
        aba,
        CornerRadius {
            nw: 14,
            ne: 14,
            sw: 0,
            se: 0,
        },
        fundo,
    );
    p.rect_filled(
        corpo,
        CornerRadius {
            nw: 0,
            ne: CANTO_CARD as u8,
            sw: CANTO_CARD as u8,
            se: CANTO_CARD as u8,
        },
        fundo,
    );
    // Curva côncava onde a aba encontra o corpo.
    let raio = 10.0;
    let canto = pos2(aba.max.x, corpo.min.y);
    let quadrado = Rect::from_min_size(pos2(canto.x, canto.y - raio), Vec2::splat(raio));
    p.rect_filled(quadrado, 0.0, fundo);
    p.circle_filled(pos2(canto.x + raio, canto.y - raio), raio, tema::FUNDO);

    let cor = TEXTO;
    // Ícone dentro de um círculo pequeno, como o "⌛ Ongoing" do print.
    let centro_ic = pos2(aba.min.x + 22.0, aba.min.y + aba_alt / 2.0 + 2.0);
    let bolha = misturar(BRANCO, Color32::from_white_alpha(140), t);
    p.circle_filled(centro_ic, 13.0, bolha);
    icone(ui, ic, centro_ic, 15.0, cor);
    p.text(
        pos2(corpo.min.x + 14.0, corpo.max.y - 13.0),
        Align2::LEFT_BOTTOM,
        rotulo,
        fonte_media(14.0),
        cor,
    );
    resp
}

/// Medidor de blocos com o limite arrastável. Devolve o limite novo, se mudou.
pub fn medidor(ui: &mut Ui, historico: &[f32], limite_db: f32, ativo: bool) -> Option<f32> {
    const LINHAS: usize = 7;
    let largura = ui.available_width();
    let colunas = historico.len().max(1);
    let gap = 4.0;
    let lado = ((largura - gap * (colunas as f32 - 1.0)) / colunas as f32).floor();
    let altura = lado * LINHAS as f32 + gap * (LINHAS as f32 - 1.0);
    let (r, resp) = ui.allocate_exact_size(vec2(largura, altura), Sense::click_and_drag());
    let faixa = nucleo::DB_MAX - nucleo::DB_MIN;
    let db_para_y = |db: f32| r.max.y - (db - nucleo::DB_MIN) / faixa * altura;
    let y_para_db = |y: f32| nucleo::DB_MIN + (r.max.y - y) / altura * faixa;

    let mut novo = None;
    if (resp.dragged() || resp.clicked())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let db = y_para_db(pos.y)
            .round()
            .clamp(nucleo::DB_MIN + 2.0, nucleo::DB_MAX - 2.0);
        if (db - limite_db).abs() >= 1.0 {
            novo = Some(db);
        }
    }
    let limite = novo.unwrap_or(limite_db);
    let p = ui.painter();
    for (c, &db) in historico.iter().enumerate() {
        let cheio = ((db - nucleo::DB_MIN) / faixa * LINHAS as f32).clamp(0.0, LINHAS as f32);
        let acima = db >= limite;
        for l in 0..LINHAS {
            let x = r.min.x + c as f32 * (lado + gap);
            let y = r.max.y - (l as f32 + 1.0) * lado - l as f32 * gap;
            let bloco = Rect::from_min_size(pos2(x, y), Vec2::splat(lado));
            let cor = if (l as f32) < cheio.floor() || (l as f32) < cheio - 0.35 {
                if acima { ROXO_MEDIO } else { ROXO_CLARO }
            } else {
                ROXO_PALIDO
            };
            p.rect_filled(bloco, CornerRadius::same(CANTO_BLOCO as u8), cor);
        }
    }
    // A linha do limite e a pílula branca com o valor (o "low ↓" do print).
    let y = db_para_y(limite);
    let txt = format!("{:.0} dB", limite);
    let gal = p.layout_no_wrap(txt, fonte_media(12.0), TEXTO);
    let pil = Rect::from_min_max(
        pos2(r.max.x - gal.size().x - 20.0, y - 12.0),
        pos2(r.max.x, y + 12.0),
    );
    p.line_segment(
        [pos2(r.min.x, y), pos2(pil.min.x - 4.0, y)],
        Stroke::new(2.0, TEXTO),
    );
    p.add(egui::epaint::RectShape::filled(
        pil.translate(vec2(0.0, 1.0)),
        CornerRadius::same(255),
        Color32::from_black_alpha(30),
    ));
    p.rect_filled(
        pil,
        CornerRadius::same(255),
        if ativo { ROXO } else { BRANCO },
    );
    p.galley(pil.center() - gal.size() / 2.0, gal, TEXTO);
    let resp = resp.on_hover_cursor(egui::CursorIcon::ResizeVertical);
    let _ = resp.on_hover_text("Arraste para o volume mínimo da sua voz");
    novo
}

/// Texto no estilo "Hello, **Max**!": parte normal e parte forte.
pub fn titulo(ui: &mut Ui, normal: &str, forte: &str) {
    let mut job = egui::text::LayoutJob::default();
    job.append(normal, 0.0, egui::TextFormat::simple(fonte(26.0), TEXTO));
    job.append(
        forte,
        0.0,
        egui::TextFormat::simple(fonte_forte(26.0), TEXTO),
    );
    ui.label(job);
}

/// Como [`titulo`], mas diminui a letra (até 18) para caber em `max` de largura.
pub fn titulo_ajustado(ui: &mut Ui, normal: &str, forte: &str, max: f32) {
    let mut tam = 26.0;
    loop {
        let mut job = egui::text::LayoutJob::default();
        job.append(normal, 0.0, egui::TextFormat::simple(fonte(tam), TEXTO));
        job.append(
            forte,
            0.0,
            egui::TextFormat::simple(fonte_forte(tam), TEXTO),
        );
        let gal = ui.painter().layout_job(job.clone());
        if gal.size().x <= max || tam <= 18.0 {
            ui.label(job);
            return;
        }
        tam -= 1.0;
    }
}

/// Card arredondado com margem interna; devolve o que o conteúdo devolver.
pub fn card<R>(ui: &mut Ui, fundo: Color32, conteudo: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(fundo)
        .corner_radius(CornerRadius::same(CANTO_CARD as u8))
        .inner_margin(egui::Margin::same(MARGEM as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            conteudo(ui)
        })
        .inner
}

/// Id estável para animações de um lugar da tela.
pub fn id(nome: &str) -> Id {
    Id::NULL.with(("league-to-talk", nome))
}

/// Interruptor liga/desliga (trilho roxo = ligado).
pub fn interruptor(ui: &mut Ui, ligado: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(44.0, 26.0), Sense::click());
    let t = ui
        .ctx()
        .animate_bool_with_time_and_easing(resp.id.with("liga"), ligado, 0.2, suave);
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(255), misturar(ESCURO_CHIP, ROXO, t));
    let x = egui::lerp(r.min.x + 13.0..=r.max.x - 13.0, t);
    p.circle_filled(
        pos2(x, r.center().y),
        10.0,
        misturar(TEXTO_CLARO_2, BRANCO, t),
    );
    resp
}

/// Linha de ajuste no card escuro: ícone, título, uma dica curta e o interruptor.
/// A linha inteira é clicável.
pub fn linha_ajuste(ui: &mut Ui, ic: Icone, titulo: &str, dica: &str, ligado: bool) -> Response {
    let largura = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 44.0), Sense::click());
    let p = ui.painter();
    let centro_ic = pos2(r.min.x + 18.0, r.center().y);
    p.circle_filled(centro_ic, 18.0, ESCURO_CHIP);
    icone(ui, ic, centro_ic, 18.0, TEXTO_CLARO);
    p.text(
        pos2(r.min.x + 46.0, r.center().y - 9.0),
        Align2::LEFT_CENTER,
        titulo,
        fonte_media(14.0),
        TEXTO_CLARO,
    );
    p.text(
        pos2(r.min.x + 46.0, r.center().y + 10.0),
        Align2::LEFT_CENTER,
        dica,
        fonte(12.0),
        TEXTO_CLARO_2,
    );
    // O interruptor desenhado por cima, na direita (o clique vale para a linha toda).
    let sw = Rect::from_min_size(pos2(r.max.x - 44.0, r.center().y - 13.0), vec2(44.0, 26.0));
    let mut filho = ui.new_child(egui::UiBuilder::new().max_rect(sw));
    let clique_sw = interruptor(&mut filho, ligado);
    resp.union(clique_sw)
}

/// Botão grande escuro com a seta num círculo branco (o "Lets start!" do print).
pub fn botao_grande(ui: &mut Ui, texto: &str, ic: Icone, largura: f32) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 52.0), Sense::click());
    let s = escala_toque(ui, &resp);
    let hover = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let r = escalar(r, s);
    let p = ui.painter();
    p.rect_filled(
        r,
        CornerRadius::same(255),
        misturar(ESCURO, Color32::BLACK, 0.3 * hover),
    );
    p.text(
        pos2(r.min.x + 22.0, r.center().y),
        Align2::LEFT_CENTER,
        texto,
        fonte_media(16.0),
        TEXTO_CLARO,
    );
    let c = pos2(r.max.x - 26.0, r.center().y);
    p.circle_filled(c, 20.0, BRANCO);
    icone(ui, ic, c, 20.0, TEXTO);
    resp
}

/// Pontinhos de progresso: o atual vira uma pílula roxa.
pub fn pontos(ui: &mut Ui, total: usize, atual: usize) {
    let largura = total as f32 * 8.0 + (total as f32 - 1.0) * 6.0 + 14.0;
    let (r, _) = ui.allocate_exact_size(vec2(largura, BOTAO), Sense::hover());
    let mut x = r.min.x;
    for i in 0..total {
        let t = ui.ctx().animate_bool_with_time_and_easing(
            id("ponto").with(i),
            i == atual,
            0.25,
            suave,
        );
        let w = 8.0 + 14.0 * t;
        let pr = Rect::from_min_size(pos2(x, r.center().y - 4.0), vec2(w, 8.0));
        let cor = if i < atual {
            ROXO_CLARO
        } else {
            misturar(CINZA_FORTE, ROXO, t)
        };
        ui.painter().rect_filled(pr, CornerRadius::same(255), cor);
        x += w + 6.0;
    }
}

/// Uma tecla desenhada (com a "borda de baixo" das teclas de verdade).
pub fn tecla_desenhada(
    ui: &Ui,
    r: Rect,
    texto: &str,
    ic: Option<Icone>,
    cor: Color32,
    cor_texto: Color32,
) {
    let p = ui.painter();
    let base = r.translate(vec2(0.0, 4.0));
    p.rect_filled(
        base,
        CornerRadius::same(14),
        misturar(cor, Color32::BLACK, 0.25),
    );
    p.rect_filled(r, CornerRadius::same(14), cor);
    let tam = (r.height() * 0.28).clamp(12.0, 26.0);
    match ic {
        Some(ic) => {
            icone(
                ui,
                ic,
                pos2(r.center().x, r.center().y - tam * 0.55),
                tam,
                cor_texto,
            );
            p.text(
                pos2(r.center().x, r.center().y + tam * 0.6),
                Align2::CENTER_CENTER,
                texto,
                fonte_forte(tam * 0.72),
                cor_texto,
            );
        }
        None => {
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                texto,
                fonte_forte(tam),
                cor_texto,
            );
        }
    }
}
