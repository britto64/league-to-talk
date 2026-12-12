//! A janela que abre pela bandeja.

pub mod componentes;
mod guia;
mod ilustracoes;
pub mod tema;

use crate::estado::{Alvo, Comando, Estado};
use crate::{controle, sistema};
use componentes::*;
use egui::{Color32, Vec2, pos2, vec2};
use nucleo::Modo;
use std::time::{Duration, Instant};
use teclas::Tecla;
use tema::*;

pub fn nome_modo(m: Modo) -> &'static str {
    match m {
        Modo::Alternar => "Liga e desliga",
        Modo::SegurarParaCalar => "Segura p/ calar",
        Modo::SempreAberto => "Sempre aberto",
        Modo::Voz => "Pela voz",
    }
}

fn icone_modo(m: Modo) -> Icone {
    match m {
        Modo::Alternar => Icone::Alternar,
        Modo::SegurarParaCalar => Icone::Mao,
        Modo::SempreAberto => Icone::Infinito,
        Modo::Voz => Icone::Onda,
    }
}

fn icone_tecla(t: Tecla) -> Icone {
    match t {
        Tecla::Mouse(_) => Icone::Mouse,
        Tecla::Teclado { .. } => Icone::Teclado,
    }
}

/// Abre a janela e só volta quando ela fechar.
pub fn abrir(estado: &Estado) {
    let escala = sistema::escala();
    let largura = LARGURA;
    let altura = 420.0;
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("League to Talk")
        .with_inner_size([largura, altura])
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top()
        .with_icon(egui::IconData {
            rgba: crate::icone::rgba(crate::icone::EstadoIcone::Falando, 64),
            width: 64,
            height: 64,
        });
    if let Some(a) = sistema::area_livre() {
        let x = (a.x + a.largura) / escala - largura - 12.0;
        let y = (a.y + a.altura) / escala - altura - 12.0;
        viewport = viewport.with_position([x, y]);
    }
    let opcoes = eframe::NativeOptions {
        viewport,
        run_and_return: true,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    controle::marcar_aberta(true);
    let estado2 = estado.clone();
    let r = eframe::run_native(
        "League to Talk",
        opcoes,
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            tema::instalar_fontes(&cc.egui_ctx);
            tema::aplicar_estilo(&cc.egui_ctx);
            estado2.definir_ui(Some(cc.egui_ctx.clone()));
            sistema::arredondar_janela(cc);
            Ok(Box::new(Janela::new(estado2)))
        }),
    );
    if let Err(e) = r {
        eprintln!("janela: {e}");
    }
    estado.definir_ui(None);
    controle::marcar_aberta(false);
}

/// Qual tela a janela mostra.
#[derive(Debug)]
enum Tela {
    Principal,
    Ajustes,
    Guia(guia::Guia),
}

struct Janela {
    estado: Estado,
    tela: Tela,
    teve_foco: bool,
    altura: f32,
    animar: bool,
}

impl Janela {
    fn new(estado: Estado) -> Self {
        let configurado = estado.dados().config.configurado;
        Self {
            estado,
            tela: if configurado {
                Tela::Principal
            } else {
                Tela::Guia(guia::Guia::new())
            },
            teve_foco: false,
            altura: 420.0,
            animar: sistema::animacoes_ligadas(),
        }
    }

    fn fechar(&self, ctx: &egui::Context) {
        let capturando = self.estado.dados().vivo.capturando.is_some();
        if capturando {
            self.estado.mandar(Comando::CancelarCaptura);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

impl eframe::App for Janela {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if controle::pegar_pedido_fechar() {
            self.fechar(ctx);
        }
        if controle::pegar_pedido_abrir() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        let foco = ctx.input(|i| i.viewport().focused);
        if foco == Some(true) {
            self.teve_foco = true;
        }
        let ficar = std::env::var_os("LTT_FICAR_ABERTA").is_some();
        // No guia a pessoa vai e volta do LoL: a janela não pode sumir.
        let no_guia = matches!(self.tela, Tela::Guia(_));
        let ocupada = no_guia || {
            let d = self.estado.dados();
            d.vivo.capturando.is_some() || d.vivo.teste_em.is_some()
        };
        // Como os menus da bandeja: clicou fora, some.
        if !ficar && self.teve_foco && foco == Some(false) && !ocupada {
            controle::marcar_fechou_por_foco();
            self.fechar(ctx);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !ocupada {
            self.fechar(ctx);
        }
    }

    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] {
        FUNDO.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if std::env::var_os("LTT_DEPURAR_QUADROS").is_some() {
            eprintln!("quadro {:?}", ctx.repaint_causes());
        }
        // Sem animação de entrada: é uma janela que se abre muitas vezes por dia
        // (regra do better-motion para menus frequentes).
        let tela = ui.max_rect();

        // Borda de 1 px para a janela não "sumir" em fundo claro.
        ui.painter().rect_stroke(
            tela,
            0.0,
            egui::Stroke::new(1.0, Color32::from_black_alpha(26)),
            egui::StrokeKind::Inside,
        );

        let conteudo = egui::Frame::new()
            .inner_margin(egui::Margin::same(MARGEM as i8))
            .show(ui, |ui| {
                ui.set_width(LARGURA - 2.0 * MARGEM);
                self.conteudo(ui);
            });
        let altura = conteudo.response.rect.height().ceil();
        if (altura - self.altura).abs() > 0.5 {
            // Cresce para cima: a janela fica presa ao canto de baixo, perto da bandeja.
            let delta = altura - self.altura;
            self.altura = altura;
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(LARGURA, altura)));
            if let Some(r) = ctx.input(|i| i.viewport().outer_rect) {
                let y = (r.min.y - delta).max(0.0);
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos2(r.min.x, y)));
            }
        }
        let vivo = self.estado.dados().vivo.clone();
        if let Some(t) = vivo.teste_em {
            let falta = t.saturating_duration_since(Instant::now());
            ctx.request_repaint_after(falta.min(Duration::from_millis(250)));
        }
        if vivo.capturando.is_some() {
            ctx.request_repaint_after(Duration::from_millis(60)); // pulsar
        }
    }
}

impl Janela {
    fn conteudo(&mut self, ui: &mut egui::Ui) {
        let (cfg, vivo) = {
            let d = self.estado.dados();
            (d.config.clone(), d.vivo.clone())
        };
        match &mut self.tela {
            Tela::Principal => self.principal(ui, &cfg, &vivo),
            Tela::Ajustes => self.ajustes(ui, &cfg),
            Tela::Guia(g) => {
                if g.mostrar(ui, &self.estado, &cfg, &vivo, self.animar) == guia::Saida::Terminou {
                    self.estado.mudar_config(|c| c.configurado = true);
                    self.tela = Tela::Principal;
                }
            }
        }
    }

    fn ajustes(&mut self, ui: &mut egui::Ui, cfg: &crate::config::Config) {
        ui.horizontal(|ui| {
            if botao_redondo(ui, Icone::Voltar, CINZA, TEXTO, "Voltar").clicked() {
                self.tela = Tela::Principal;
            }
            ui.add_space(4.0);
            titulo(ui, "", "Ajustes");
        });
        ui.add_space(ESPACO_GRUPO);
        card(ui, ESCURO, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            if linha_ajuste(
                ui,
                Icone::Controle,
                "Só durante a partida",
                "Fora do LoL, nada é apertado",
                cfg.so_no_lol,
            )
            .clicked()
            {
                self.estado.mudar_config(|c| c.so_no_lol = !c.so_no_lol);
            }
            let ic = if cfg.som { Icone::Som } else { Icone::SomOff };
            if linha_ajuste(
                ui,
                ic,
                "Bipe ao ligar e desligar",
                "Quando você usa a sua tecla",
                cfg.som,
            )
            .clicked()
            {
                self.estado.mudar_config(|c| c.som = !c.som);
            }
            if linha_ajuste(
                ui,
                Icone::Ligar,
                "Abrir com o Windows",
                "Já começa aqui na bandeja",
                cfg.iniciar_com_windows,
            )
            .clicked()
            {
                self.estado
                    .mudar_config(|c| c.iniciar_com_windows = !c.iniciar_com_windows);
            }
        });
        ui.add_space(ESPACO);
        let largura = ui.available_width();
        if botao_grande(ui, "Ver o guia de novo", Icone::Repetir, largura).clicked() {
            self.tela = Tela::Guia(guia::Guia::new());
        }
    }

    fn principal(
        &mut self,
        ui: &mut egui::Ui,
        cfg: &crate::config::Config,
        vivo: &crate::estado::Vivo,
    ) {
        let ctx = ui.ctx().clone();

        // ── Topo: microfone grande, título e fechar ──────────────────────────
        ui.horizontal(|ui| {
            let falando = vivo.apertada;
            let (r, resp) = ui.allocate_exact_size(Vec2::splat(48.0), egui::Sense::click());
            let t = ctx.animate_bool_with_time_and_easing(id("mic"), falando, 0.3, suave);
            let s = escala_toque(ui, &resp);
            ui.painter()
                .circle_filled(r.center(), 24.0 * s, misturar(ESCURO, ROXO, t));
            // Troca de ícone com cruzamento: escala 0,25→1 e opacidade
            // (só opacidade se o Windows pede menos animação).
            let lado = 22.0 * s;
            let (sai, entra) = if self.animar {
                (1.0 - 0.75 * t, 0.25 + 0.75 * t)
            } else {
                (1.0, 1.0)
            };
            if t < 1.0 {
                icone(
                    ui,
                    Icone::MicrofoneOff,
                    r.center(),
                    lado * sai,
                    Color32::WHITE.gamma_multiply(1.0 - t),
                );
            }
            if t > 0.0 {
                icone(
                    ui,
                    Icone::Microfone,
                    r.center(),
                    lado * entra,
                    TEXTO.gamma_multiply(t),
                );
            }
            let dica = format!("Modo: {}", nome_modo(cfg.modo));
            if resp.on_hover_text(dica).clicked() {
                // Atalho: o círculo grande troca para o próximo modo.
                let i = Modo::TODOS.iter().position(|m| *m == cfg.modo).unwrap_or(0);
                let prox = Modo::TODOS[(i + 1) % Modo::TODOS.len()];
                self.estado.mudar_config(|c| c.modo = prox);
            }
            ui.add_space(4.0);
            let (normal, forte) = titulo_estado(cfg, vivo);
            // Sobra o espaço dos dois botões redondos da direita.
            let max = ui.available_width() - 2.0 * BOTAO - 2.0 * ESPACO;
            titulo_ajustado(ui, &normal, &forte, max);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if botao_redondo(
                    ui,
                    Icone::Fechar,
                    CINZA,
                    TEXTO,
                    "Fechar (o app continua na bandeja)",
                )
                .clicked()
                {
                    self.fechar(&ctx);
                }
                if botao_redondo(ui, Icone::Ajustes, CINZA, TEXTO, "Ajustes").clicked() {
                    self.tela = Tela::Ajustes;
                }
            });
        });

        // ── Avisos (só quando falta algo) ───────────────────────────────────
        if cfg.modo == Modo::Voz && vivo.erro_mic.is_some() {
            ui.add_space(ESPACO);
            if pilula(
                ui,
                Some(Icone::MicrofoneOff),
                "Microfone bloqueado",
                EstiloPilula::AVISO,
                0.0,
            )
            .on_hover_text(vivo.erro_mic.clone().unwrap_or_default())
            .clicked()
            {
                sistema::abrir_privacidade_microfone();
            }
        }
        if vivo.envio_recusado {
            ui.add_space(ESPACO);
            let _ = pilula(
                ui,
                Some(Icone::Controle),
                "O Windows bloqueou a tecla",
                EstiloPilula::AVISO,
                0.0,
            )
            .on_hover_text(
                "O LoL está aberto como administrador. Abra o League to Talk como administrador também.",
            );
        }

        ui.add_space(ESPACO_GRUPO);

        // ── Modos: 2 × 2 cards com aba ───────────────────────────────────────
        let lado = (ui.available_width() - ESPACO) / 2.0;
        for linha in Modo::TODOS.chunks(2) {
            ui.horizontal(|ui| {
                for &m in linha {
                    if card_modo(
                        ui,
                        vec2(lado, 86.0),
                        icone_modo(m),
                        nome_modo(m),
                        cfg.modo == m,
                    )
                    .on_hover_ui(|ui| {
                        // O desenho do modo: sua tecla em cima, microfone embaixo.
                        let (r, _) =
                            ui.allocate_exact_size(vec2(220.0, 56.0), egui::Sense::hover());
                        let tempo = ui.input(|i| i.time) as f32;
                        ilustracoes::diagrama_modo(ui, r, m, tempo, false);
                        ui.ctx().request_repaint_after(Duration::from_millis(33));
                    })
                    .clicked()
                        && cfg.modo != m
                    {
                        self.estado.mudar_config(|c| c.modo = m);
                    }
                }
            });
        }

        // ── Voz: medidor e microfone ────────────────────────────────────────
        if cfg.modo == Modo::Voz {
            ui.add_space(ESPACO);
            card(ui, BRANCO, |ui| {
                let historico: Vec<f32> = vivo.historico.iter().copied().collect();
                if let Some(novo) = medidor(ui, &historico, cfg.voz.limite_db, vivo.quer_falar) {
                    self.estado.mudar_config(|c| c.voz.limite_db = novo);
                }
                ui.add_space(ESPACO + 4.0);
                ui.horizontal(|ui| {
                    let nome = cfg
                        .microfone
                        .clone()
                        .or(vivo.nome_mic.clone())
                        .unwrap_or_else(|| "Microfone".into());
                    let nome_curto = encurtar(&nome, 22);
                    let r = pilula(
                        ui,
                        Some(Icone::Microfone),
                        &nome_curto,
                        EstiloPilula::CLARA,
                        0.0,
                    )
                    .on_hover_text(format!("{nome}\nClique para trocar"));
                    if r.clicked() {
                        let proximo = proximo_microfone(&vivo.microfones, cfg.microfone.as_deref());
                        self.estado.mudar_config(|c| c.microfone = proximo);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let e = if cfg.voz.filtro {
                            EstiloPilula::ROXA
                        } else {
                            EstiloPilula::CLARA
                        };
                        if pilula(ui, Some(Icone::Onda), "Filtro", e, 0.0)
                            .on_hover_text("Ignora teclado, mouse e barulho que não é voz")
                            .clicked()
                        {
                            self.estado.mudar_config(|c| c.voz.filtro = !c.voz.filtro);
                        }
                    });
                });
            });
        }

        // Outro grupo: o dobro do espaço de dentro dos grupos.
        ui.add_space(ESPACO_GRUPO);

        // ── Card escuro: as teclas e as opções ──────────────────────────────
        card(ui, ESCURO, |ui| {
            ui.horizontal(|ui| {
                let pulso = 0.5 + 0.5 * (ctx.input(|i| i.time) as f32 * 6.0).sin();
                let estilo_captura = EstiloPilula { fundo: misturar(ROXO_MEDIO, ROXO, pulso), ..EstiloPilula::ROXA };

                let (txt, e) = if vivo.capturando == Some(Alvo::Sua) {
                    ("…".to_owned(), estilo_captura)
                } else {
                    (cfg.tecla_sua.nome(), EstiloPilula::ESCURA)
                };
                if pilula(ui, Some(icone_tecla(cfg.tecla_sua)), &txt, e, 108.0)
                    .on_hover_text("A sua tecla. Clique e aperte a nova (Esc cancela).")
                    .clicked()
                {
                    self.estado.mandar(Comando::Capturar(Alvo::Sua));
                }
                let (r, _) = ui.allocate_exact_size(vec2(18.0, PILULA), egui::Sense::hover());
                let p = ui.painter();
                let y = r.center().y;
                p.line_segment([pos2(r.min.x + 2.0, y), pos2(r.max.x - 3.0, y)], egui::Stroke::new(1.5, TEXTO_CLARO_2));
                p.line_segment([pos2(r.max.x - 7.0, y - 4.0), pos2(r.max.x - 3.0, y)], egui::Stroke::new(1.5, TEXTO_CLARO_2));
                p.line_segment([pos2(r.max.x - 7.0, y + 4.0), pos2(r.max.x - 3.0, y)], egui::Stroke::new(1.5, TEXTO_CLARO_2));

                let (txt, e) = if vivo.capturando == Some(Alvo::Lol) {
                    ("…".to_owned(), estilo_captura)
                } else {
                    (cfg.tecla_lol.nome(), EstiloPilula::ESCURA)
                };
                if pilula(ui, Some(Icone::Controle), &txt, e, 92.0)
                    .on_hover_text("A tecla de \"apertar para falar\" no LoL. Clique e aperte a nova (Esc cancela).")
                    .clicked()
                {
                    self.estado.mandar(Comando::Capturar(Alvo::Lol));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    match vivo.teste_em {
                        Some(t) => {
                            let falta = t.saturating_duration_since(Instant::now()).as_secs_f32().ceil() as u32;
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(BOTAO), egui::Sense::hover());
                            ui.painter().circle_filled(r.center(), BOTAO / 2.0, ROXO);
                            if falta > 0 {
                                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, falta.to_string(), fonte_forte(15.0), TEXTO);
                            } else {
                                icone(ui, Icone::Confirmar, r.center(), ICONE, TEXTO);
                            }
                        }
                        None => {
                            let dica = format!(
                                "Aperta {} daqui a 5 s: volte ao LoL e clique no campo do atalho de voz",
                                cfg.tecla_lol.nome()
                            );
                            if botao_redondo(ui, Icone::Tocar, ESCURO_CHIP, TEXTO_CLARO, &dica).clicked() {
                                self.estado.mandar(Comando::Testar);
                            }
                        }
                    }
                });
            });
        });
    }
}

/// "Mic **aberto**", "Esperando o **LoL**", "Aperte a **tecla**"...
fn titulo_estado(cfg: &crate::config::Config, v: &crate::estado::Vivo) -> (String, String) {
    if v.capturando.is_some() {
        return ("Aperte a ".into(), "tecla".into());
    }
    if let Some(t) = v.teste_em {
        let falta = t
            .saturating_duration_since(Instant::now())
            .as_secs_f32()
            .ceil() as u32;
        return if falta > 0 {
            ("Teste em ".into(), format!("{falta} s"))
        } else {
            ("Enviando ".into(), cfg.tecla_lol.nome())
        };
    }
    if v.apertada {
        ("Mic ".into(), "aberto".into())
    } else if v.quer_falar && cfg.so_no_lol && !v.lol_na_frente {
        ("Fora do ".into(), "LoL".into())
    } else {
        ("Mic ".into(), "fechado".into())
    }
}

fn encurtar(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_owned()
    } else {
        let mut t: String = s.chars().take(max - 1).collect();
        t.push('…');
        t
    }
}

/// Padrão → 1º → 2º → ... → padrão.
fn proximo_microfone(lista: &[String], atual: Option<&str>) -> Option<String> {
    match atual {
        None => lista.first().cloned(),
        Some(a) => {
            let i = lista.iter().position(|m| m == a);
            match i {
                Some(i) if i + 1 < lista.len() => Some(lista[i + 1].clone()),
                _ => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn microfones_em_roda() {
        let l = vec!["A".to_owned(), "B".to_owned()];
        assert_eq!(proximo_microfone(&l, None), Some("A".into()));
        assert_eq!(proximo_microfone(&l, Some("A")), Some("B".into()));
        assert_eq!(proximo_microfone(&l, Some("B")), None);
        assert_eq!(proximo_microfone(&l, Some("sumiu")), None);
        assert_eq!(proximo_microfone(&[], None), None);
    }

    #[test]
    fn encurta_nomes_longos() {
        assert_eq!(encurtar("Headset", 10), "Headset");
        assert_eq!(
            encurtar("Microfone (Realtek High Definition)", 10),
            "Microfone…"
        );
    }
}
