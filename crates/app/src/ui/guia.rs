//! O guia da primeira vez: 6 telas, quase só desenho.

use super::componentes::*;
use super::ilustracoes;
use super::tema::*;
use super::{icone_modo, icone_tecla, nome_modo};
use crate::config::Config;
use crate::estado::{Alvo, Comando, Estado, Vivo};
use egui::{Align2, CornerRadius, Rect, Sense, Stroke, Ui, UiBuilder, pos2, vec2};
use nucleo::Modo;
use std::time::Instant;

/// Altura fixa das telas do guia, para a janela não pular de tamanho.
pub const ALTURA: f32 = 520.0;
const TOTAL: usize = 6;

/// O que o guia pede para a janela.
#[derive(Debug, PartialEq, Eq)]
pub enum Saida {
    Continua,
    Terminou,
}

#[derive(Debug)]
pub struct Guia {
    passo: usize,
    mudou_em: Instant,
    aberto_em: Instant,
    /// Viu o teste da tecla do LoL acontecer (para perguntar se gravou).
    testou: bool,
    teste_rodando: bool,
}

impl Default for Guia {
    fn default() -> Self {
        Self::new()
    }
}

/// Um pedaço da tela com o seu próprio `Ui`.
fn em<R>(ui: &mut Ui, r: Rect, f: impl FnOnce(&mut Ui) -> R) -> R {
    let mut filho = ui.new_child(
        UiBuilder::new()
            .max_rect(r)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    f(&mut filho)
}

fn centro_x(
    ui: &mut Ui,
    r: Rect,
    largura: f32,
    altura: f32,
    f: impl FnOnce(&mut Ui) -> egui::Response,
) -> egui::Response {
    let rr = Rect::from_min_size(
        pos2(r.center().x - largura / 2.0, r.min.y),
        vec2(largura, altura),
    );
    em(ui, rr, f)
}

impl Guia {
    pub fn new() -> Self {
        Self {
            passo: 0,
            mudou_em: Instant::now(),
            aberto_em: Instant::now(),
            testou: false,
            teste_rodando: false,
        }
    }

    fn ir(&mut self, passo: usize, estado: &Estado) {
        // Saindo do passo da tecla: para de esperar tecla.
        if self.passo == 2 || self.passo == 3 {
            estado.mandar(Comando::CancelarCaptura);
        }
        self.passo = passo.min(TOTAL - 1);
        self.mudou_em = Instant::now();
        if self.passo == 2 {
            estado.mandar(Comando::Capturar(Alvo::Sua));
        }
    }

    pub fn mostrar(
        &mut self,
        ui: &mut Ui,
        estado: &Estado,
        cfg: &Config,
        vivo: &Vivo,
        animar: bool,
    ) -> Saida {
        let ctx = ui.ctx().clone();
        let tempo = self.aberto_em.elapsed().as_secs_f32();
        // Animações contínuas (diagramas, setas): ~30 quadros por segundo bastam.
        ctx.request_repaint_after(std::time::Duration::from_millis(33));

        // Troca de tela: aparece em 250 ms, vindo 8 px da direita.
        let t = (self.mudou_em.elapsed().as_secs_f32() / 0.25).min(1.0);
        let e = suave(t);
        ui.set_opacity(e);
        let dx = if animar { 8.0 * (1.0 - e) } else { 0.0 };

        if self.teste_rodando && vivo.teste_em.is_none() {
            self.testou = true;
        }
        self.teste_rodando = vivo.teste_em.is_some();

        let (pagina, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), ALTURA), Sense::hover());
        let pagina = pagina.translate(vec2(dx, 0.0));
        let mut saida = Saida::Continua;

        if self.passo > 0 {
            // Cabeçalho: voltar, pontinhos, pular.
            let topo = Rect::from_min_size(pagina.min, vec2(pagina.width(), BOTAO));
            em(ui, topo, |ui| {
                ui.horizontal(|ui| {
                    if botao_redondo(ui, Icone::Voltar, CINZA, TEXTO, "Voltar").clicked() {
                        self.ir(self.passo - 1, estado);
                    }
                    let resto = ui.available_width();
                    let largura_pontos = TOTAL as f32 * 14.0 + 14.0;
                    ui.add_space((resto - largura_pontos) / 2.0 - 24.0);
                    pontos(ui, TOTAL, self.passo);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let r = ui.add(
                            egui::Label::new(
                                egui::RichText::new("Pular")
                                    .font(fonte_media(13.0))
                                    .color(TEXTO_CLARO_2),
                            )
                            .sense(Sense::click()),
                        );
                        if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            saida = Saida::Terminou;
                        }
                    });
                });
            });
        }
        let corpo = Rect::from_min_max(pos2(pagina.min.x, pagina.min.y + 52.0), pagina.max);
        let botao = Rect::from_min_max(pos2(pagina.min.x, pagina.max.y - 52.0), pagina.max);

        match self.passo {
            0 => {
                if self.abertura(ui, pagina, estado) {
                    saida = Saida::Terminou;
                }
            }
            1 => {
                em(ui, corpo, |ui| titulo(ui, "Como ", "funciona"));
                let r = Rect::from_min_size(
                    pos2(corpo.min.x, corpo.min.y + 70.0),
                    vec2(corpo.width(), 120.0),
                );
                ilustracoes::fluxo(
                    ui,
                    r,
                    &cfg.tecla_sua.nome(),
                    icone_tecla(cfg.tecla_sua),
                    &cfg.tecla_lol.nome(),
                    tempo,
                );
                let p = ui.painter();
                let y = corpo.min.y + 230.0;
                frase(
                    p,
                    pos2(corpo.center().x, y),
                    &[("Você aperta a ", false), ("sua", true), (" tecla.", false)],
                );
                frase(
                    p,
                    pos2(corpo.center().x, y + 26.0),
                    &[
                        ("O app aperta a do ", false),
                        ("LoL", true),
                        (" por você.", false),
                    ],
                );
                // Os 4 jeitos, só os ícones (o passo 4 explica).
                let y2 = corpo.min.y + 300.0;
                let lado = 56.0;
                let vao = (corpo.width() - 4.0 * lado) / 3.0;
                for (i, m) in Modo::TODOS.iter().enumerate() {
                    let c = pos2(
                        corpo.min.x + lado / 2.0 + i as f32 * (lado + vao),
                        y2 + lado / 2.0,
                    );
                    let rr = Rect::from_center_size(c, vec2(lado, lado));
                    p.rect_filled(
                        rr,
                        CornerRadius::same(18),
                        if i == 0 { ROXO } else { CINZA },
                    );
                    icone(ui, icone_modo(*m), c, 22.0, TEXTO);
                }
                frase(
                    p,
                    pos2(corpo.center().x, y2 + lado + 18.0),
                    &[("4 jeitos de usar", false)],
                );
                if em(ui, botao, |ui| {
                    botao_grande(ui, "Continuar", Icone::Avancar, botao.width())
                })
                .clicked()
                {
                    self.ir(2, estado);
                }
            }
            2 => {
                em(ui, corpo, |ui| titulo(ui, "Sua ", "tecla"));
                let esperando = vivo.capturando == Some(Alvo::Sua);
                let tecla_r = Rect::from_center_size(
                    pos2(corpo.center().x, corpo.min.y + 150.0),
                    vec2(150.0, 120.0),
                );
                let pulso = 0.5 + 0.5 * (tempo * 5.0).sin();
                if esperando {
                    tecla_desenhada(
                        ui,
                        tecla_r,
                        "…",
                        Some(Icone::Clique),
                        misturar(ROXO_CLARO, ROXO, pulso),
                        TEXTO,
                    );
                } else {
                    tecla_desenhada(
                        ui,
                        tecla_r,
                        &cfg.tecla_sua.nome(),
                        Some(icone_tecla(cfg.tecla_sua)),
                        ROXO,
                        TEXTO,
                    );
                    let c = pos2(tecla_r.max.x - 6.0, tecla_r.min.y + 6.0);
                    ui.painter().circle_filled(c, 14.0, ESCURO);
                    icone(ui, Icone::Confirmar, c, 16.0, TEXTO_CLARO);
                }
                let y = corpo.min.y + 250.0;
                if esperando {
                    frase(
                        ui.painter(),
                        pos2(corpo.center().x, y),
                        &[("Aperte a tecla ou o botão do mouse", false)],
                    );
                    frase_cinza(
                        ui.painter(),
                        pos2(corpo.center().x, y + 24.0),
                        "que você quer usar para falar",
                    );
                } else {
                    let r = Rect::from_min_size(
                        pos2(corpo.min.x, y - 12.0),
                        vec2(corpo.width(), PILULA),
                    );
                    let trocar = centro_x(ui, r, 120.0, PILULA, |ui| {
                        pilula(
                            ui,
                            Some(Icone::Repetir),
                            "Trocar",
                            EstiloPilula::CLARA,
                            120.0,
                        )
                    });
                    if trocar.clicked() {
                        estado.mandar(Comando::Capturar(Alvo::Sua));
                    }
                }
                // Dica com desenho: botão lateral do mouse.
                let dica = Rect::from_min_size(
                    pos2(corpo.min.x, corpo.min.y + 320.0),
                    vec2(corpo.width(), 64.0),
                );
                let p = ui.painter();
                p.rect_filled(dica, CornerRadius::same(CANTO_CARD as u8), BRANCO);
                let c = pos2(dica.min.x + 34.0, dica.center().y);
                p.circle_filled(c, 20.0, ROXO_PALIDO);
                icone(ui, Icone::Mouse, c, 22.0, TEXTO);
                p.text(
                    pos2(dica.min.x + 64.0, dica.center().y - 9.0),
                    Align2::LEFT_CENTER,
                    "Botão lateral do mouse",
                    fonte_media(14.0),
                    TEXTO,
                );
                p.text(
                    pos2(dica.min.x + 64.0, dica.center().y + 10.0),
                    Align2::LEFT_CENTER,
                    "o mais fácil no meio da luta",
                    fonte(12.0),
                    TEXTO_CLARO_2,
                );
                if em(ui, botao, |ui| {
                    botao_grande(ui, "Continuar", Icone::Avancar, botao.width())
                })
                .clicked()
                {
                    self.ir(3, estado);
                }
            }
            3 => {
                saida = self.passo_lol(ui, corpo, botao, estado, cfg, vivo, tempo);
            }
            4 => {
                em(ui, corpo, |ui| titulo(ui, "Seu ", "modo"));
                let mut y = corpo.min.y + 56.0;
                for m in Modo::TODOS {
                    let r = Rect::from_min_size(pos2(corpo.min.x, y), vec2(corpo.width(), 72.0));
                    let resp = ui.interact(
                        r,
                        super::componentes::id("guia-modo").with(m as u8),
                        Sense::click(),
                    );
                    let sel = cfg.modo == m;
                    let t = ui.ctx().animate_bool_with_time_and_easing(
                        resp.id.with("sel"),
                        sel,
                        0.25,
                        suave,
                    );
                    let p = ui.painter();
                    p.rect_filled(
                        r,
                        CornerRadius::same(CANTO_CARD as u8),
                        misturar(CINZA, ROXO, t),
                    );
                    let c = pos2(r.min.x + 28.0, r.min.y + 24.0);
                    p.circle_filled(
                        c,
                        14.0,
                        if sel {
                            egui::Color32::from_white_alpha(140)
                        } else {
                            BRANCO
                        },
                    );
                    icone(ui, icone_modo(m), c, 16.0, TEXTO);
                    p.text(
                        pos2(r.min.x + 16.0, r.max.y - 16.0),
                        Align2::LEFT_CENTER,
                        nome_modo(m),
                        fonte_media(14.0),
                        TEXTO,
                    );
                    let d = Rect::from_min_max(
                        pos2(r.min.x + 140.0, r.min.y + 10.0),
                        pos2(r.max.x - 14.0, r.max.y - 10.0),
                    );
                    ilustracoes::diagrama_modo(ui, d, m, tempo, sel);
                    if resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                        && !sel
                    {
                        estado.mudar_config(|c| c.modo = m);
                    }
                    y += 80.0;
                }
                if em(ui, botao, |ui| {
                    botao_grande(ui, "Continuar", Icone::Avancar, botao.width())
                })
                .clicked()
                {
                    self.ir(5, estado);
                }
            }
            _ => {
                em(ui, corpo, |ui| titulo(ui, "Tudo ", "pronto"));
                let r = Rect::from_min_size(
                    pos2(corpo.min.x, corpo.min.y + 56.0),
                    vec2(corpo.width(), 140.0),
                );
                ilustracoes::bandeja(ui, r, tempo);
                let p = ui.painter();
                frase(
                    p,
                    pos2(corpo.center().x, corpo.min.y + 230.0),
                    &[
                        ("Fica aqui, perto do ", false),
                        ("relógio", true),
                        (".", false),
                    ],
                );
                frase_cinza(
                    p,
                    pos2(corpo.center().x, corpo.min.y + 254.0),
                    "Clique no ícone para abrir",
                );
                // Legenda das duas cores do ícone.
                let y = corpo.min.y + 300.0;
                let metade = corpo.width() / 2.0;
                for (i, (fundo, ic, cor, rotulo)) in [
                    (ROXO, Icone::Microfone, TEXTO, "falando"),
                    (ESCURO, Icone::MicrofoneOff, TEXTO_CLARO, "calado"),
                ]
                .into_iter()
                .enumerate()
                {
                    let cel = Rect::from_min_size(
                        pos2(corpo.min.x + i as f32 * (metade + 4.0), y),
                        vec2(metade - 4.0, 72.0),
                    );
                    p.rect_filled(cel, CornerRadius::same(CANTO_CARD as u8), BRANCO);
                    let c = pos2(cel.min.x + 36.0, cel.center().y);
                    p.circle_filled(c, 20.0, fundo);
                    icone(ui, ic, c, 20.0, cor);
                    p.text(
                        pos2(cel.min.x + 66.0, cel.center().y),
                        Align2::LEFT_CENTER,
                        rotulo,
                        fonte_media(15.0),
                        TEXTO,
                    );
                }
                if em(ui, botao, |ui| {
                    botao_grande(ui, "Começar", Icone::Confirmar, botao.width())
                })
                .clicked()
                {
                    saida = Saida::Terminou;
                }
            }
        }
        if saida == Saida::Terminou {
            estado.mandar(Comando::CancelarCaptura);
        }
        saida
    }

    /// Tela de abertura: blocos roxos, manchete grande e o botão escuro.
    fn abertura(&mut self, ui: &mut Ui, pagina: Rect, estado: &Estado) -> bool {
        ilustracoes::mosaico(ui, pagina);
        let p = ui.painter();
        // Selo pequeno no alto, como o "Manage your projects" do print.
        let selo = ["Apertar para falar,", "no automático."];
        let mut y = pagina.min.y + 22.0;
        for l in selo {
            let gal = p.layout_no_wrap(l.to_owned(), fonte_forte(14.0), TEXTO);
            let f = Rect::from_min_size(pos2(pagina.min.x + 18.0, y), gal.size() + vec2(12.0, 4.0));
            p.rect_filled(f, 0.0, ROXO_CLARO);
            let h = gal.size().y;
            p.galley(pos2(f.min.x + 6.0, y + 2.0), gal, TEXTO);
            y += h + 4.0;
        }
        // Ícone grande do app no meio dos blocos.
        let c = pos2(pagina.max.x - 70.0, pagina.min.y + 170.0);
        p.circle_filled(c, 44.0, ESCURO);
        icone(ui, Icone::Microfone, c, 40.0, TEXTO_CLARO);
        // Manchete.
        ilustracoes::manchete(
            ui,
            pos2(pagina.min.x + 24.0, pagina.max.y - 250.0),
            &["Fale no LoL", "sem travar", "o dedo."],
            38.0,
        );
        let botao = Rect::from_min_max(
            pos2(pagina.min.x + 16.0, pagina.max.y - 68.0),
            pos2(pagina.max.x - 16.0, pagina.max.y - 16.0),
        );
        let mut fim = false;
        if em(ui, botao, |ui| {
            botao_grande(ui, "Vamos lá", Icone::Avancar, botao.width())
        })
        .clicked()
        {
            self.ir(1, estado);
        }
        let pular = Rect::from_min_size(
            pos2(pagina.max.x - 70.0, pagina.min.y + 18.0),
            vec2(56.0, 24.0),
        );
        let r = ui.interact(
            pular,
            super::componentes::id("pular-abertura"),
            Sense::click(),
        );
        ui.painter().text(
            pular.center(),
            Align2::CENTER_CENTER,
            "Pular",
            fonte_media(13.0),
            TEXTO,
        );
        if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            fim = true;
        }
        fim
    }

    #[allow(clippy::too_many_arguments)]
    fn passo_lol(
        &mut self,
        ui: &mut Ui,
        corpo: Rect,
        botao: Rect,
        estado: &Estado,
        cfg: &Config,
        vivo: &Vivo,
        tempo: f32,
    ) -> Saida {
        em(ui, corpo, |ui| titulo(ui, "No ", "LoL"));
        let tecla = cfg.tecla_lol.nome();
        let contando = vivo.teste_em.is_some();
        let passos: [(Icone, String); 5] = [
            (Icone::Tocar, "Aperte o botão aqui embaixo".into()),
            (Icone::Controle, "Volte para o LoL".into()),
            (Icone::Ajustes, "Abra as configurações".into()),
            (Icone::Clique, "Clique em \"apertar p/ falar\"".into()),
            (Icone::Relogio, format!("Espere: a {tecla} entra sozinha")),
        ];
        // Qual passo destacar agora.
        let atual = if self.testou {
            5
        } else if contando {
            let falta = vivo.teste_em.map_or(0.0, |t| {
                t.saturating_duration_since(Instant::now()).as_secs_f32()
            });
            // 5 s divididos entre os passos 2, 3, 4 e 5.
            (1 + ((nucleo::ESPERA_TESTE.as_secs_f32() - falta) / 1.25) as usize).min(4)
        } else {
            0
        };
        let p = ui.painter();
        let mut y = corpo.min.y + 56.0;
        for (i, (ic, texto)) in passos.iter().enumerate() {
            let r = Rect::from_min_size(pos2(corpo.min.x, y), vec2(corpo.width(), 44.0));
            let destaque = i == atual;
            let feito = i < atual;
            p.rect_filled(
                r,
                CornerRadius::same(255),
                if destaque { ROXO } else { BRANCO },
            );
            let c = pos2(r.min.x + 22.0, r.center().y);
            p.circle_filled(
                c,
                14.0,
                if destaque {
                    egui::Color32::from_white_alpha(150)
                } else {
                    ROXO_PALIDO
                },
            );
            if feito {
                icone(ui, Icone::Confirmar, c, 14.0, TEXTO);
            } else {
                p.text(
                    c,
                    Align2::CENTER_CENTER,
                    (i + 1).to_string(),
                    fonte_forte(13.0),
                    TEXTO,
                );
            }
            icone(ui, *ic, pos2(r.min.x + 54.0, r.center().y), 18.0, TEXTO);
            p.text(
                pos2(r.min.x + 72.0, r.center().y),
                Align2::LEFT_CENTER,
                texto,
                fonte_media(13.5),
                if feito { TEXTO_CLARO_2 } else { TEXTO },
            );
            y += 50.0;
        }

        // Trocar a tecla do LoL (se o LoL não aceitar a F13).
        let outra = Rect::from_min_size(
            pos2(corpo.min.x, botao.min.y - 46.0),
            vec2(corpo.width(), PILULA),
        );
        let capturando_lol = vivo.capturando == Some(Alvo::Lol);
        let rotulo = if capturando_lol {
            "Aperte a nova tecla…".to_owned()
        } else {
            format!("Tecla no LoL: {tecla}")
        };
        let est = if capturando_lol {
            EstiloPilula::ROXA
        } else {
            EstiloPilula::CLARA
        };
        if centro_x(ui, outra, 210.0, PILULA, |ui| {
            pilula(ui, Some(Icone::Controle), &rotulo, est, 210.0)
        })
        .on_hover_text("Se o LoL não aceitar essa tecla, clique e aperte outra que você nunca usa")
        .clicked()
        {
            estado.mandar(Comando::Capturar(Alvo::Lol));
        }

        if contando {
            // Contagem com anel que se fecha.
            let falta = vivo.teste_em.map_or(0.0, |t| {
                t.saturating_duration_since(Instant::now()).as_secs_f32()
            });
            let total = nucleo::ESPERA_TESTE.as_secs_f32();
            let p = ui.painter();
            p.rect_filled(botao, CornerRadius::same(255), ESCURO);
            let c = pos2(botao.max.x - 26.0, botao.center().y);
            p.circle_filled(c, 20.0, ESCURO_CHIP);
            anel(p, c, 20.0, 1.0 - falta / total);
            p.text(
                c,
                Align2::CENTER_CENTER,
                format!("{}", falta.ceil() as u32),
                fonte_forte(15.0),
                TEXTO_CLARO,
            );
            let txt = if falta > 0.0 {
                "Volte para o LoL…"
            } else {
                "Enviando…"
            };
            p.text(
                pos2(botao.min.x + 22.0, botao.center().y),
                Align2::LEFT_CENTER,
                txt,
                fonte_media(16.0),
                TEXTO_CLARO,
            );
            let _ = tempo;
        } else if self.testou {
            // Gravou? Sim segue; não tenta de novo.
            let meio = botao.width() / 2.0;
            let sim = Rect::from_min_size(botao.min, vec2(meio - 4.0, botao.height()));
            let nao = Rect::from_min_max(pos2(botao.min.x + meio + 4.0, botao.min.y), botao.max);
            if em(ui, sim, |ui| {
                botao_grande(ui, "Gravou", Icone::Confirmar, sim.width())
            })
            .clicked()
            {
                self.ir(4, estado);
            }
            if em(ui, nao, |ui| {
                botao_grande(ui, "De novo", Icone::Repetir, nao.width())
            })
            .clicked()
            {
                self.testou = false;
                estado.mandar(Comando::Testar);
            }
        } else if em(ui, botao, |ui| {
            botao_grande(ui, &format!("Enviar {tecla}"), Icone::Tocar, botao.width())
        })
        .clicked()
        {
            estado.mandar(Comando::Testar);
        }
        Saida::Continua
    }
}

/// Frase centrada com partes em negrito.
fn frase(p: &egui::Painter, centro: egui::Pos2, partes: &[(&str, bool)]) {
    let mut job = egui::text::LayoutJob::default();
    for (t, forte) in partes {
        let f = if *forte {
            fonte_forte(16.0)
        } else {
            fonte(16.0)
        };
        job.append(t, 0.0, egui::TextFormat::simple(f, TEXTO));
    }
    let gal = p.layout_job(job);
    p.galley(
        pos2(centro.x - gal.size().x / 2.0, centro.y - gal.size().y / 2.0),
        gal,
        TEXTO,
    );
}

fn frase_cinza(p: &egui::Painter, centro: egui::Pos2, texto: &str) {
    p.text(
        centro,
        Align2::CENTER_CENTER,
        texto,
        fonte(13.0),
        TEXTO_CLARO_2,
    );
}

/// Anel de progresso (0 a 1), começando no topo.
fn anel(p: &egui::Painter, c: egui::Pos2, raio: f32, progresso: f32) {
    let n = 48;
    let fim = progresso.clamp(0.0, 1.0);
    let pontos: Vec<egui::Pos2> = (0..=n)
        .map(|i| {
            let a =
                -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * fim * i as f32 / n as f32;
            pos2(c.x + raio * a.cos(), c.y + raio * a.sin())
        })
        .collect();
    if fim > 0.0 {
        p.add(egui::Shape::line(pontos, Stroke::new(3.0, ROXO)));
    }
}
