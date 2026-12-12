//! Cores, fontes, cantos e espaçamentos, medidos no print de referência.

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;

// Cores (medidas no print).
pub const FUNDO: Color32 = Color32::from_rgb(0xF8, 0xF8, 0xF8);
pub const BRANCO: Color32 = Color32::WHITE;
pub const CINZA: Color32 = Color32::from_rgb(0xE4, 0xE4, 0xE4);
pub const CINZA_FORTE: Color32 = Color32::from_rgb(0xD7, 0xD7, 0xD7);
pub const ESCURO: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x3A);
/// Pílulas e chips dentro do card escuro.
pub const ESCURO_CHIP: Color32 = Color32::from_rgb(0x4C, 0x4C, 0x4C);
pub const ROXO: Color32 = Color32::from_rgb(0xBE, 0x80, 0xED);
pub const ROXO_MEDIO: Color32 = Color32::from_rgb(0xA5, 0x73, 0xCA);
pub const ROXO_CLARO: Color32 = Color32::from_rgb(0xCF, 0xB3, 0xE3);
pub const ROXO_PALIDO: Color32 = Color32::from_rgb(0xEF, 0xE9, 0xF3);
pub const LARANJA: Color32 = Color32::from_rgb(0xF0, 0x64, 0x3C);
pub const LARANJA_FUNDO: Color32 = Color32::from_rgb(0xFF, 0xE5, 0xD6);
pub const TEXTO: Color32 = Color32::from_rgb(0x1C, 0x1C, 0x1C);
pub const TEXTO_CLARO: Color32 = Color32::WHITE;
pub const TEXTO_CLARO_2: Color32 = Color32::from_rgb(0xA8, 0xA8, 0xA8);

// Cantos. Regra: canto de fora = canto de dentro + espaço entre eles.
pub const CANTO_CARD: f32 = 20.0;
pub const CANTO_BLOCO: f32 = 4.0;

// Espaços (grade de 4).
pub const MARGEM: f32 = 16.0;
pub const ESPACO: f32 = 8.0;
pub const ESPACO_GRUPO: f32 = 16.0;

// Tamanhos.
pub const LARGURA: f32 = 360.0;
pub const BOTAO: f32 = 36.0;
pub const PILULA: f32 = 32.0;
pub const ICONE: f32 = 18.0;

pub fn fonte(tamanho: f32) -> FontId {
    FontId::new(tamanho, FontFamily::Proportional)
}

pub fn fonte_media(tamanho: f32) -> FontId {
    FontId::new(tamanho, FontFamily::Name("media".into()))
}

pub fn fonte_forte(tamanho: f32) -> FontId {
    FontId::new(tamanho, FontFamily::Name("forte".into()))
}

/// Geist (licença OFL) em três pesos, embutida no .exe.
pub fn instalar_fontes(ctx: &egui::Context) {
    let mut f = FontDefinitions::default();
    let fontes = [
        (
            "geist",
            &include_bytes!("../../../../assets/fontes/Geist-Regular.ttf")[..],
        ),
        (
            "geist-media",
            &include_bytes!("../../../../assets/fontes/Geist-Medium.ttf")[..],
        ),
        (
            "geist-forte",
            &include_bytes!("../../../../assets/fontes/Geist-SemiBold.ttf")[..],
        ),
    ];
    for (nome, bytes) in fontes {
        f.font_data
            .insert(nome.into(), Arc::new(FontData::from_static(bytes)));
    }
    let reserva: Vec<String> = f
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let com = |principal: &str| {
        let mut v = vec![principal.to_owned()];
        v.extend(reserva.iter().cloned());
        v
    };
    f.families.insert(FontFamily::Proportional, com("geist"));
    f.families
        .insert(FontFamily::Name("media".into()), com("geist-media"));
    f.families
        .insert(FontFamily::Name("forte".into()), com("geist-forte"));
    ctx.set_fonts(f);
}

pub fn aplicar_estilo(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    ctx.global_style_mut(|s| {
        s.visuals.panel_fill = FUNDO;
        s.visuals.window_fill = FUNDO;
        s.visuals.override_text_color = Some(TEXTO);
        s.visuals.selection.bg_fill = ROXO_CLARO;
        s.spacing.item_spacing = egui::vec2(ESPACO, ESPACO);
        s.interaction.tooltip_delay = 0.35;
        s.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
    });
}
