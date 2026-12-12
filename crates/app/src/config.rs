//! O que fica salvo entre uma abertura e outra.
//! Windows: %APPDATA%\LeagueToTalk\config.json. Outros sistemas: ~/.config/league-to-talk.

use nucleo::{AjustesVoz, Modo};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use teclas::Tecla;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub modo: Modo,
    /// A tecla que a pessoa aperta.
    pub tecla_sua: Tecla,
    /// A tecla ligada ao "apertar para falar" dentro do LoL.
    pub tecla_lol: Tecla,
    /// Só apertar a tecla do LoL com a partida na frente.
    pub so_no_lol: bool,
    /// Som curto ao abrir e fechar pela sua tecla.
    pub som: bool,
    pub iniciar_com_windows: bool,
    pub voz: AjustesVoz,
    /// Nome do microfone; `None` = o padrão do Windows.
    pub microfone: Option<String>,
    /// Já passou pelo guia da primeira vez.
    pub configurado: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            modo: Modo::Alternar,
            tecla_sua: Tecla::MOUSE4,
            tecla_lol: Tecla::F13,
            so_no_lol: true,
            som: true,
            iniciar_com_windows: false,
            voz: AjustesVoz::default(),
            microfone: None,
            configurado: false,
        }
    }
}

fn pasta() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("LTT_PASTA") {
        return Some(PathBuf::from(p));
    }
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("LeagueToTalk"))
    } else {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("league-to-talk"))
    }
}

fn arquivo() -> Option<PathBuf> {
    pasta().map(|p| p.join("config.json"))
}

/// Onde a versão 0.1.0 (ainda com o nome "Voz LoL") guardava a config.
fn arquivo_antigo() -> Option<PathBuf> {
    if std::env::var_os("LTT_PASTA").is_some() {
        return None; // testes: nada de pasta antiga
    }
    let dir = if cfg!(windows) {
        std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("VozLoL"))
    } else {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("vozlol"))
    };
    dir.map(|d| d.join("config.json"))
}

impl Config {
    /// Lê do disco; arquivo faltando ou estragado vira o padrão.
    /// Na primeira vez com o nome novo, traz a config da pasta antiga.
    pub fn carregar() -> Self {
        let ler = |f: Option<PathBuf>| {
            f.and_then(|f| std::fs::read_to_string(f).ok())
                .and_then(|t| serde_json::from_str::<Config>(&t).ok())
        };
        if let Some(c) = ler(arquivo()) {
            return c;
        }
        match ler(arquivo_antigo()) {
            Some(c) => {
                c.salvar();
                c
            }
            None => Config::default(),
        }
    }

    /// Grava num arquivo temporário e troca, para nunca deixar meio arquivo.
    pub fn salvar(&self) {
        let (Some(dir), Some(alvo)) = (pasta(), arquivo()) else {
            return;
        };
        let _ = std::fs::create_dir_all(&dir);
        let tmp = dir.join("config.json.tmp");
        if let Ok(txt) = serde_json::to_string_pretty(self)
            && std::fs::write(&tmp, txt).is_ok()
        {
            let _ = std::fs::rename(&tmp, &alvo);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_e_volta() {
        let c = Config {
            modo: Modo::Voz,
            microfone: Some("Headset".into()),
            ..Config::default()
        };
        let t = serde_json::to_string(&c).unwrap();
        assert_eq!(serde_json::from_str::<Config>(&t).unwrap(), c);
    }

    #[test]
    fn campo_faltando_usa_o_padrao() {
        let c: Config = serde_json::from_str(r#"{"modo":"SempreAberto"}"#).unwrap();
        assert_eq!(c.modo, Modo::SempreAberto);
        assert_eq!(c.tecla_lol, Tecla::F13);
        assert!(c.so_no_lol);
    }

    #[test]
    fn salva_e_carrega_numa_pasta() {
        let dir = std::env::temp_dir().join(format!("league-to-talk-teste-{}", std::process::id()));
        // SAFETY: teste de thread única para variáveis de ambiente.
        unsafe { std::env::set_var("LTT_PASTA", &dir) };
        let c = Config {
            som: false,
            ..Config::default()
        };
        c.salvar();
        assert_eq!(Config::carregar(), c);
        let _ = std::fs::remove_dir_all(dir);
    }
}
