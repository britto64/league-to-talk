use super::*;

fn ms(v: u64) -> Duration {
    Duration::from_millis(v)
}

fn motor(modo: Modo) -> Motor {
    let mut m = Motor::new(
        modo,
        true,
        AjustesVoz {
            filtro: false,
            ..AjustesVoz::default()
        },
    );
    // Começa com o LoL na frente; os testes de foco mudam isso.
    let _ = m.foco_lol(true);
    m
}

#[test]
fn alternar_abre_e_fecha_a_cada_toque() {
    let mut m = Motor::new(Modo::Alternar, true, AjustesVoz::default());
    assert_eq!(m.foco_lol(true), None);
    assert_eq!(m.tecla_desceu(), Some(Acao::Apertar));
    assert_eq!(m.tecla_subiu(), None);
    assert_eq!(m.tecla_desceu(), Some(Acao::Soltar));
    assert_eq!(m.tecla_subiu(), None);
}

#[test]
fn repeticao_do_teclado_nao_alterna_de_novo() {
    let mut m = motor(Modo::Alternar);
    assert_eq!(m.tecla_desceu(), Some(Acao::Apertar));
    assert_eq!(m.tecla_desceu(), None);
    assert_eq!(m.tecla_desceu(), None);
    assert!(m.tecla_apertada());
}

#[test]
fn segurar_para_calar() {
    let mut m = Motor::new(Modo::SegurarParaCalar, true, AjustesVoz::default());
    assert_eq!(m.foco_lol(true), Some(Acao::Apertar));
    assert_eq!(m.tecla_desceu(), Some(Acao::Soltar));
    assert_eq!(m.tecla_subiu(), Some(Acao::Apertar));
}

#[test]
fn sempre_aberto_com_mudo_na_tecla() {
    let mut m = Motor::new(Modo::SempreAberto, true, AjustesVoz::default());
    assert_eq!(m.foco_lol(true), Some(Acao::Apertar));
    assert_eq!(m.tecla_desceu(), Some(Acao::Soltar));
    assert_eq!(m.tecla_subiu(), None);
    assert_eq!(m.tecla_desceu(), Some(Acao::Apertar));
}

#[test]
fn so_no_lol_solta_ao_sair_do_jogo_e_volta() {
    let mut m = motor(Modo::SempreAberto);
    assert!(m.tecla_apertada());
    assert_eq!(m.foco_lol(false), Some(Acao::Soltar));
    // O estado do usuário é mantido: voltou ao jogo, volta a falar.
    assert_eq!(m.foco_lol(true), Some(Acao::Apertar));
}

#[test]
fn sem_so_no_lol_funciona_em_qualquer_janela() {
    let mut m = Motor::new(Modo::Alternar, false, AjustesVoz::default());
    assert_eq!(m.tecla_desceu(), Some(Acao::Apertar));
    assert_eq!(m.mudar_so_no_lol(true), Some(Acao::Soltar));
}

#[test]
fn trocar_de_modo_no_meio_da_fala_solta() {
    let mut m = motor(Modo::Alternar);
    assert_eq!(m.tecla_desceu(), Some(Acao::Apertar));
    let _ = m.tecla_subiu();
    // Alternar aberto -> Voz em silêncio: tem que soltar.
    assert_eq!(m.mudar_modo(Modo::Voz), Some(Acao::Soltar));
    // E voltar para Alternar começa fechado.
    assert_eq!(m.mudar_modo(Modo::Alternar), None);
    assert!(!m.tecla_apertada());
}

#[test]
fn soltar_tudo_solta_e_nao_repete() {
    let mut m = motor(Modo::SempreAberto);
    assert_eq!(m.soltar_tudo(), Some(Acao::Soltar));
    assert_eq!(m.soltar_tudo(), None);
}

#[test]
fn voz_abre_com_dois_quadros_e_fecha_depois_do_silencio() {
    let mut m = motor(Modo::Voz);
    assert_eq!(m.nivel(-20.0, None, ms(0)), None, "um quadro só não abre");
    assert_eq!(m.nivel(-20.0, None, ms(10)), Some(Acao::Apertar));
    // Pausa curta entre palavras: continua aberto.
    for t in (20..300).step_by(10) {
        assert_eq!(m.nivel(-55.0, None, ms(t)), None, "fechou cedo em {t} ms");
    }
    assert_eq!(m.nivel(-20.0, None, ms(300)), None);
    // Silêncio longo: fecha 400 ms depois do último som (300 ms).
    let mut fechou_em = None;
    for t in (310..900).step_by(10) {
        if m.nivel(-55.0, None, ms(t)) == Some(Acao::Soltar) {
            fechou_em = Some(t);
            break;
        }
    }
    assert_eq!(fechou_em, Some(700));
}

#[test]
fn voz_ignora_estalo_curto() {
    let mut m = motor(Modo::Voz);
    assert_eq!(m.nivel(-5.0, None, ms(0)), None);
    assert_eq!(m.nivel(-55.0, None, ms(10)), None);
    assert_eq!(m.nivel(-5.0, None, ms(20)), None);
    assert!(!m.tecla_apertada());
}

#[test]
fn voz_com_filtro_ignora_barulho_que_nao_e_voz() {
    let mut m = Motor::new(
        Modo::Voz,
        false,
        AjustesVoz {
            filtro: true,
            ..AjustesVoz::default()
        },
    );
    for t in (0..200).step_by(10) {
        assert_eq!(m.nivel(-10.0, Some(0.05), ms(t)), None);
    }
    // Um estalo isolado com chance alta não abre (a média sobe devagar).
    assert_eq!(m.nivel(-10.0, Some(0.95), ms(200)), None);
    assert_eq!(m.nivel(-10.0, Some(0.05), ms(210)), None);
    // Voz de verdade: vários quadros seguidos com chance alta.
    let abriu = (220..400)
        .step_by(10)
        .find(|&t| m.nivel(-10.0, Some(0.95), ms(t)) == Some(Acao::Apertar));
    assert!(abriu.is_some_and(|t| t <= 280), "abriu em {abriu:?}");
    // Já falando, um quadro com chance baixa não derruba.
    assert_eq!(m.nivel(-10.0, Some(0.1), ms(400)), None);
    assert!(m.tecla_apertada());
}

#[test]
fn voz_segurar_a_tecla_cala() {
    let mut m = motor(Modo::Voz);
    let _ = m.nivel(-20.0, None, ms(0));
    assert_eq!(m.nivel(-20.0, None, ms(10)), Some(Acao::Apertar));
    assert_eq!(m.tecla_desceu(), Some(Acao::Soltar));
    assert_eq!(m.nivel(-20.0, None, ms(20)), None);
    assert_eq!(m.tecla_subiu(), Some(Acao::Apertar));
}

#[test]
fn voz_fecha_se_o_microfone_parar_de_mandar_audio() {
    let mut m = motor(Modo::Voz);
    let _ = m.nivel(-20.0, None, ms(0));
    let _ = m.nivel(-20.0, None, ms(10));
    assert!(m.tecla_apertada());
    assert_eq!(m.tique(ms(200)), None);
    assert_eq!(m.tique(ms(420)), Some(Acao::Soltar));
    assert_eq!(m.voz().nivel_db(), detector::DB_MIN);
}

#[test]
fn teste_de_atalho_aperta_fora_do_jogo_e_solta() {
    let mut m = Motor::new(Modo::Alternar, true, AjustesVoz::default());
    m.agendar_teste(ms(0));
    let espera = ESPERA_TESTE.as_millis() as u64;
    assert_eq!(m.tique(ms(espera - 10)), None);
    assert_eq!(m.tique(ms(espera)), Some(Acao::Apertar));
    assert_eq!(m.tique(ms(espera + 200)), None);
    assert_eq!(m.tique(ms(espera + 400)), Some(Acao::Soltar));
    assert!(!m.teste_agendado());
}

#[test]
fn modo_serializa_estavel() {
    let txt = serde_json::to_string(&Modo::SegurarParaCalar).unwrap();
    assert_eq!(txt, "\"SegurarParaCalar\"");
}
