//! Microfone: lê o áudio, mede o volume a cada 10 ms e, se pedido,
//! pergunta ao filtro de ruído (RNNoise) se aquilo é voz.

mod processador;
pub use processador::{Processador, Quadro, AMOSTRAS_POR_QUADRO, TAXA};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};
use std::fmt;

/// Por que o microfone não abriu.
#[derive(Debug)]
pub enum ErroMic {
    /// Nenhum microfone ligado.
    SemMicrofone,
    /// O Windows negou (privacidade) ou o aparelho está ocupado.
    Bloqueado(String),
}

impl fmt::Display for ErroMic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroMic::SemMicrofone => write!(f, "nenhum microfone encontrado"),
            ErroMic::Bloqueado(m) => write!(f, "microfone bloqueado: {m}"),
        }
    }
}

impl std::error::Error for ErroMic {}

/// O microfone aberto. Fechar = soltar este valor.
pub struct Microfone {
    _stream: cpal::Stream,
    nome: String,
}

impl fmt::Debug for Microfone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Microfone").field("nome", &self.nome).finish()
    }
}

impl Microfone {
    pub fn nome(&self) -> &str {
        &self.nome
    }
}

/// Nomes dos microfones disponíveis.
pub fn listar() -> Vec<String> {
    let host = cpal::default_host();
    host.input_devices()
        .map(|it| it.filter_map(|d| d.description().ok().map(|x| x.name().to_owned())).collect())
        .unwrap_or_default()
}

/// Abre o microfone `nome` (ou o padrão do Windows) e chama `ao_quadro`
/// a cada 10 ms, na thread de áudio. `ao_erro` avisa se o aparelho sumir.
pub fn abrir(
    nome: Option<&str>,
    filtro: bool,
    ao_quadro: impl FnMut(Quadro) + Send + 'static,
    ao_erro: impl FnMut(String) + Send + 'static,
) -> Result<Microfone, ErroMic> {
    let host = cpal::default_host();
    let escolhido = nome.and_then(|n| {
        host.input_devices()
            .ok()?
            .find(|d| d.description().is_ok_and(|x| x.name() == n))
    });
    let dispositivo = escolhido
        .or_else(|| host.default_input_device())
        .ok_or(ErroMic::SemMicrofone)?;
    let nome = dispositivo
        .description()
        .map(|d| d.name().to_owned())
        .unwrap_or_else(|_| "microfone".to_owned());
    let config = dispositivo
        .default_input_config()
        .map_err(|e| ErroMic::Bloqueado(e.to_string()))?;
    let canais = usize::from(config.channels()).max(1);
    let processador = Processador::new(config.sample_rate(), filtro);
    let cfg = config.config();

    let stream = match config.sample_format() {
        SampleFormat::F32 => montar::<f32>(&dispositivo, cfg, canais, processador, ao_quadro, ao_erro),
        SampleFormat::I16 => montar::<i16>(&dispositivo, cfg, canais, processador, ao_quadro, ao_erro),
        SampleFormat::I32 => montar::<i32>(&dispositivo, cfg, canais, processador, ao_quadro, ao_erro),
        SampleFormat::U16 => montar::<u16>(&dispositivo, cfg, canais, processador, ao_quadro, ao_erro),
        outro => return Err(ErroMic::Bloqueado(format!("formato {outro:?} não suportado"))),
    }
    .map_err(|e| ErroMic::Bloqueado(e.to_string()))?;
    stream.play().map_err(|e| ErroMic::Bloqueado(e.to_string()))?;
    Ok(Microfone { _stream: stream, nome })
}

fn montar<T>(
    dispositivo: &cpal::Device,
    cfg: cpal::StreamConfig,
    canais: usize,
    mut processador: Processador,
    mut ao_quadro: impl FnMut(Quadro) + Send + 'static,
    mut ao_erro: impl FnMut(String) + Send + 'static,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let mut mono = Vec::with_capacity(4096);
    dispositivo.build_input_stream::<T, _, _>(
        cfg,
        move |dados: &[T], _| {
            mono.clear();
            mono.extend(dados.chunks(canais).map(|c| {
                c.iter().map(|s| f32::from_sample(*s)).sum::<f32>() / canais as f32
            }));
            processador.alimentar(&mono, &mut ao_quadro);
        },
        move |e| ao_erro(e.to_string()),
        None,
    )
}
