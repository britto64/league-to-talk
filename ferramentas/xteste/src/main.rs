//! xteste: controla uma tela X virtual (Xvfb) para testar o app no Wine.
//!
//! xteste mover X Y | clicar X Y | tecla CODIGO desce|sobe|toca | botao N desce|sobe|toca
//! xteste print arquivo.png [x y largura altura] | janelas | fundo RRGGBB
//! xteste gravar pasta x y largura altura quadros_por_segundo segundos

use std::{env, thread, time::Duration};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt as _, ImageFormat, Window};
use x11rb::protocol::xtest::ConnectionExt as _;

const KEY_PRESS: u8 = 2;
const KEY_RELEASE: u8 = 3;
const BUTTON_PRESS: u8 = 4;
const BUTTON_RELEASE: u8 = 5;
const MOTION: u8 = 6;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let (conn, tela) = x11rb::connect(None).expect("sem DISPLAY");
    let raiz = conn.setup().roots[tela].root;
    let n = |i: usize| -> i32 { args[i].parse().expect("número") };
    let fake = |tipo: u8, detalhe: u8, x: i16, y: i16| {
        conn.xtest_fake_input(tipo, detalhe, 0, raiz, x, y, 0).unwrap();
        conn.flush().unwrap();
    };
    match args[0].as_str() {
        "mover" => fake(MOTION, 0, n(1) as i16, n(2) as i16),
        "clicar" => {
            fake(MOTION, 0, n(1) as i16, n(2) as i16);
            thread::sleep(Duration::from_millis(50));
            fake(BUTTON_PRESS, 1, 0, 0);
            thread::sleep(Duration::from_millis(50));
            fake(BUTTON_RELEASE, 1, 0, 0);
        }
        "tecla" | "botao" => {
            let (desce, sobe) = if args[0] == "tecla" { (KEY_PRESS, KEY_RELEASE) } else { (BUTTON_PRESS, BUTTON_RELEASE) };
            let codigo = n(1) as u8;
            match args[2].as_str() {
                "desce" => fake(desce, codigo, 0, 0),
                "sobe" => fake(sobe, codigo, 0, 0),
                _ => {
                    fake(desce, codigo, 0, 0);
                    thread::sleep(Duration::from_millis(80));
                    fake(sobe, codigo, 0, 0);
                }
            }
        }
        "print" => {
            let geo = conn.get_geometry(raiz).unwrap().reply().unwrap();
            let (x, y, l, a) = if args.len() >= 6 {
                (n(2) as i16, n(3) as i16, n(4) as u16, n(5) as u16)
            } else {
                (0, 0, geo.width, geo.height)
            };
            let img = conn.get_image(ImageFormat::Z_PIXMAP, raiz, x, y, l, a, !0).unwrap().reply().unwrap();
            let mut rgb = Vec::with_capacity(l as usize * a as usize * 3);
            for px in img.data.chunks(4) {
                rgb.extend_from_slice(&[px[2], px[1], px[0]]);
            }
            let f = std::fs::File::create(&args[1]).unwrap();
            let mut enc = png::Encoder::new(std::io::BufWriter::new(f), u32::from(l), u32::from(a));
            enc.set_color(png::ColorType::Rgb);
            enc.write_header().unwrap().write_image_data(&rgb).unwrap();
        }
        "janelas" => listar(&conn, raiz, 0),
        "fundo" => {
            // Cor do fundo da tela (RRGGBB), para os prints não ficarem com preto em volta.
            let cor = u32::from_str_radix(&args[1], 16).expect("cor RRGGBB");
            use x11rb::protocol::xproto::ChangeWindowAttributesAux;
            conn.change_window_attributes(raiz, &ChangeWindowAttributesAux::new().background_pixel(cor)).unwrap();
            conn.clear_area(false, raiz, 0, 0, 0, 0).unwrap();
        }
        "gravar" => {
            // Quadros com o horário (ms desde 1970) no nome, para casar com os eventos.
            let pasta = std::path::PathBuf::from(&args[1]);
            std::fs::create_dir_all(&pasta).unwrap();
            let (x, y, l, a) = (n(2) as i16, n(3) as i16, n(4) as u16, n(5) as u16);
            let fps = n(6).max(1) as u64;
            let fim = std::time::Instant::now() + Duration::from_secs(n(7) as u64);
            let passo = Duration::from_millis(1000 / fps);
            let mut proximo = std::time::Instant::now();
            while std::time::Instant::now() < fim {
                let img = conn.get_image(ImageFormat::Z_PIXMAP, raiz, x, y, l, a, !0).unwrap().reply().unwrap();
                let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
                let mut rgb = Vec::with_capacity(l as usize * a as usize * 3);
                for px in img.data.chunks(4) {
                    rgb.extend_from_slice(&[px[2], px[1], px[0]]);
                }
                let f = std::fs::File::create(pasta.join(format!("{ms}.png"))).unwrap();
                let mut enc = png::Encoder::new(std::io::BufWriter::new(f), u32::from(l), u32::from(a));
                enc.set_color(png::ColorType::Rgb);
                enc.set_compression(png::Compression::Fast);
                enc.write_header().unwrap().write_image_data(&rgb).unwrap();
                proximo += passo;
                thread::sleep(proximo.saturating_duration_since(std::time::Instant::now()));
            }
        }
        outro => panic!("comando desconhecido: {outro}"),
    }
    conn.flush().unwrap();
    conn.get_input_focus().unwrap().reply().unwrap();
}

fn listar(conn: &impl Connection, w: Window, nivel: usize) {
    let filhos = conn.query_tree(w).unwrap().reply().unwrap().children;
    for f in filhos {
        let g = conn.get_geometry(f).unwrap().reply().unwrap();
        let attr = conn.get_window_attributes(f).unwrap().reply().unwrap();
        let nome = conn
            .get_property(false, f, x11rb::protocol::xproto::AtomEnum::WM_NAME, x11rb::protocol::xproto::AtomEnum::STRING, 0, 64)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| String::from_utf8_lossy(&r.value).into_owned())
            .unwrap_or_default();
        if attr.map_state == x11rb::protocol::xproto::MapState::VIEWABLE {
            println!("{}{f:#x} {}x{}+{}+{} {nome}", "  ".repeat(nivel), g.width, g.height, g.x, g.y);
        }
        listar(conn, f, nivel + 1);
    }
}
