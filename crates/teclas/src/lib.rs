//! Teclas: ouvir a sua tecla (Raw Input, só leitura) e apertar a tecla do LoL
//! (SendInput com scan code). Fora do Windows tudo vira uma casca vazia,
//! para o resto do projeto compilar e testar no Linux.

use serde::{Deserialize, Serialize};

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::*;

#[cfg(not(windows))]
mod casca;
#[cfg(not(windows))]
pub use casca::*;

/// Uma tecla do teclado ou um botão do mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tecla {
    Teclado {
        /// Código físico da tecla (scan code, conjunto 1).
        scan: u16,
        /// Tecla estendida (prefixo E0): setas, Ctrl direito etc.
        estendida: bool,
        /// Código virtual, usado quando a tecla não tem scan code.
        vk: u16,
    },
    /// 1 = esquerdo, 2 = direito, 3 = meio, 4 e 5 = laterais.
    Mouse(u8),
}

impl Tecla {
    /// F13: existe no Windows, não existe no teclado.
    pub const F13: Tecla = Tecla::Teclado {
        scan: 0x64,
        estendida: false,
        vk: 0x7C,
    };
    /// Botão lateral de trás do mouse.
    pub const MOUSE4: Tecla = Tecla::Mouse(4);

    /// Mesma tecla física? Compara pelo scan code quando existe.
    pub fn mesma(&self, outra: &Tecla) -> bool {
        match (self, outra) {
            (
                Tecla::Teclado {
                    scan: a,
                    estendida: ea,
                    vk: va,
                },
                Tecla::Teclado {
                    scan: b,
                    estendida: eb,
                    vk: vb,
                },
            ) => {
                if *a != 0 && *b != 0 {
                    a == b && ea == eb
                } else {
                    va == vb
                }
            }
            (Tecla::Mouse(a), Tecla::Mouse(b)) => a == b,
            _ => false,
        }
    }

    /// Clique esquerdo e direito não servem como tecla de falar.
    pub fn pode_ser_escolhida(&self) -> bool {
        !matches!(self, Tecla::Mouse(1 | 2))
    }

    /// Cabe num número, para ficar num atômico (lido sem cadeado no gancho de pânico).
    pub fn para_u64(self) -> u64 {
        match self {
            Tecla::Teclado {
                scan,
                estendida,
                vk,
            } => (1 << 40) | (u64::from(estendida) << 32) | (u64::from(scan) << 16) | u64::from(vk),
            Tecla::Mouse(n) => (2 << 40) | u64::from(n),
        }
    }

    /// O contrário de [`Tecla::para_u64`].
    pub fn de_u64(v: u64) -> Option<Tecla> {
        match v >> 40 {
            1 => Some(Tecla::Teclado {
                scan: (v >> 16) as u16,
                estendida: (v >> 32) & 1 == 1,
                vk: v as u16,
            }),
            2 => Some(Tecla::Mouse(v as u8)),
            _ => None,
        }
    }

    /// Nome curto para a tela: "F13", "Mouse 4", "V".
    pub fn nome(&self) -> String {
        match self {
            Tecla::Mouse(n) => format!("Mouse {n}"),
            // F13–F24 não existem no teclado: alguns sistemas dão nomes estranhos.
            Tecla::Teclado {
                vk: vk @ 0x7C..=0x87,
                ..
            } => nome_reserva(*vk),
            Tecla::Teclado {
                scan,
                estendida,
                vk,
            } => nome_do_sistema(*scan, *estendida).unwrap_or_else(|| nome_reserva(*vk)),
        }
    }
}

/// Nome pelo código virtual, para quando o Windows não dá um.
fn nome_reserva(vk: u16) -> String {
    match vk {
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x30..=0x39 | 0x41..=0x5A => char::from(vk as u8).to_string(),
        0x14 => "Caps Lock".into(),
        0x13 => "Pause".into(),
        0x91 => "Scroll Lock".into(),
        0x2D => "Insert".into(),
        0x24 => "Home".into(),
        0x23 => "End".into(),
        _ => format!("Tecla {vk:#04X}"),
    }
}

/// O que a escuta manda: a tecla desceu ou subiu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoTecla {
    Desceu(Tecla),
    Subiu(Tecla),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesma_tecla_pelo_scan_code() {
        let a = Tecla::Teclado {
            scan: 0x2F,
            estendida: false,
            vk: 0x56,
        };
        let b = Tecla::Teclado {
            scan: 0x2F,
            estendida: false,
            vk: 0,
        };
        let ctrl_esq = Tecla::Teclado {
            scan: 0x1D,
            estendida: false,
            vk: 0x11,
        };
        let ctrl_dir = Tecla::Teclado {
            scan: 0x1D,
            estendida: true,
            vk: 0x11,
        };
        assert!(a.mesma(&b));
        assert!(!ctrl_esq.mesma(&ctrl_dir));
        assert!(!Tecla::MOUSE4.mesma(&a));
    }

    #[test]
    fn nomes_de_reserva() {
        assert_eq!(nome_reserva(0x7C), "F13");
        assert_eq!(nome_reserva(0x56), "V");
        assert_eq!(Tecla::Mouse(5).nome(), "Mouse 5");
        assert_eq!(Tecla::F13.nome(), "F13");
    }

    #[test]
    fn ida_e_volta_pelo_numero() {
        let seta = Tecla::Teclado {
            scan: 0x48,
            estendida: true,
            vk: 0x26,
        };
        for t in [Tecla::F13, Tecla::MOUSE4, seta] {
            assert_eq!(Tecla::de_u64(t.para_u64()), Some(t));
        }
        assert_eq!(Tecla::de_u64(0), None);
    }

    #[test]
    fn clique_comum_nao_pode() {
        assert!(!Tecla::Mouse(1).pode_ser_escolhida());
        assert!(Tecla::MOUSE4.pode_ser_escolhida());
        assert!(Tecla::F13.pode_ser_escolhida());
    }
}
