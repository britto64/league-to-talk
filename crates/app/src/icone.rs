//! Desenha o ícone da bandeja a partir dos SVGs do coolicons.

use crate::ui::tema;
use resvg::{tiny_skia, usvg};

/// O que o ícone mostra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoIcone {
    /// Tecla do LoL apertada: roxo com microfone.
    Falando,
    /// Calado: escuro com microfone cortado.
    Calado,
    /// Calado e com um problema (microfone bloqueado etc.): pinta laranja no canto.
    Aviso,
}

impl EstadoIcone {
    pub const TODOS: [EstadoIcone; 3] = [
        EstadoIcone::Falando,
        EstadoIcone::Calado,
        EstadoIcone::Aviso,
    ];
}

const MIC: &str = include_str!("../../../assets/icones/microphone.svg");
const MIC_OFF: &str = include_str!("../../../assets/icones/microphone-off.svg");

/// Só o miolo do SVG (sem a tag <svg>).
fn miolo(svg: &str) -> &str {
    let ini = svg.find('>').map_or(0, |i| i + 1);
    let fim = svg.rfind("</svg>").unwrap_or(svg.len());
    &svg[ini..fim]
}

fn hex(c: egui::Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

pub fn svg(estado: EstadoIcone) -> String {
    let (fundo, desenho) = match estado {
        EstadoIcone::Falando => (tema::ROXO, MIC),
        EstadoIcone::Calado | EstadoIcone::Aviso => (tema::ESCURO, MIC_OFF),
    };
    let ponto = if estado == EstadoIcone::Aviso {
        format!(
            r#"<circle cx="19.5" cy="4.5" r="4.5" fill="{}"/>"#,
            hex(tema::LARANJA)
        )
    } else {
        String::new()
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="12" fill="{}"/><g transform="translate(4.2 4.2) scale(0.65)" stroke-width="2.6">{}</g>{ponto}</svg>"#,
        hex(fundo),
        miolo(desenho).replace("stroke-width=\"2\"", "stroke-width=\"2.6\"")
    )
}

/// RGBA sem pré-multiplicar, `lado` × `lado`.
pub fn rgba(estado: EstadoIcone, lado: u32) -> Vec<u8> {
    let arvore =
        usvg::Tree::from_str(&svg(estado), &usvg::Options::default()).expect("svg do ícone");
    let mut tela = tiny_skia::Pixmap::new(lado, lado).expect("tamanho do ícone");
    let escala = lado as f32 / 24.0;
    resvg::render(
        &arvore,
        tiny_skia::Transform::from_scale(escala, escala),
        &mut tela.as_mut(),
    );
    tela.pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px(v: &[u8], lado: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * lado + x) * 4) as usize;
        [v[i], v[i + 1], v[i + 2], v[i + 3]]
    }

    #[test]
    fn cantos_transparentes_e_fundo_na_cor_certa() {
        for e in EstadoIcone::TODOS {
            let v = rgba(e, 32);
            assert_eq!(
                px(&v, 32, 0, 31)[3],
                0,
                "{e:?}: canto deveria ser transparente"
            );
            // Logo abaixo do microfone, ainda dentro do círculo: cor de fundo.
            let p = px(&v, 32, 5, 16);
            let esperado = if e == EstadoIcone::Falando {
                tema::ROXO
            } else {
                tema::ESCURO
            };
            assert_eq!(
                [p[0], p[1], p[2]],
                [esperado.r(), esperado.g(), esperado.b()],
                "{e:?}"
            );
        }
    }

    #[test]
    fn aviso_tem_ponto_laranja() {
        let v = rgba(EstadoIcone::Aviso, 32);
        let p = px(&v, 32, 26, 6);
        assert_eq!(
            [p[0], p[1], p[2]],
            [tema::LARANJA.r(), tema::LARANJA.g(), tema::LARANJA.b()]
        );
    }

    #[test]
    fn microfone_branco_no_meio() {
        let v = rgba(EstadoIcone::Falando, 64);
        // Haste do microfone, no centro horizontal, embaixo.
        let branco = (36..52).any(|y| px(&v, 64, 32, y)[0] > 240 && px(&v, 64, 32, y)[2] > 240);
        assert!(branco);
    }
}

/// Gera os PNGs do ícone do .exe: `LTT_ICONE_SAIDA=pasta cargo test -p league-to-talk -- --ignored gerar_pngs`.
#[cfg(test)]
mod gerar {
    #[test]
    #[ignore = "só para regerar assets/league-to-talk.ico"]
    fn gerar_pngs() {
        let pasta = std::path::PathBuf::from(std::env::var("LTT_ICONE_SAIDA").expect("pasta"));
        for lado in [16u32, 20, 24, 32, 40, 48, 64, 128, 256] {
            let rgba = super::rgba(super::EstadoIcone::Falando, lado);
            let mut tela = resvg::tiny_skia::Pixmap::new(lado, lado).unwrap();
            for (px, c) in tela.pixels_mut().iter_mut().zip(rgba.chunks(4)) {
                *px = resvg::tiny_skia::ColorU8::from_rgba(c[0], c[1], c[2], c[3]).premultiply();
            }
            tela.save_png(pasta.join(format!("{lado}.png"))).unwrap();
        }
    }
}
