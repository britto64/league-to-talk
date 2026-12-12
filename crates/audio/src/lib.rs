//! Microfone: lê o áudio, mede o volume a cada 10 ms e, se pedido,
//! pergunta ao filtro de ruído (RNNoise) se aquilo é voz.

mod processador;
pub use processador::{AMOSTRAS_POR_QUADRO, Processador, Quadro, TAXA};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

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
    _fonte: Fonte,
    nome: String,
}

enum Fonte {
    Aparelho(#[allow(dead_code)] cpal::Stream),
    /// Teste: um .wav tocado em tempo real no lugar do microfone.
    Arquivo(Arc<AtomicBool>),
}

impl Drop for Fonte {
    fn drop(&mut self) {
        if let Fonte::Arquivo(parar) = self {
            parar.store(true, Ordering::Relaxed);
        }
    }
}

impl fmt::Debug for Microfone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Microfone")
            .field("nome", &self.nome)
            .finish()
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
        .map(|it| {
            it.filter_map(|d| d.description().ok().map(|x| x.name().to_owned()))
                .collect()
        })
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
    if let Some(arq) = std::env::var_os("VOZLOL_AUDIO_ARQUIVO") {
        return abrir_arquivo(arq.into(), filtro, ao_quadro);
    }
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
        SampleFormat::F32 => {
            montar::<f32>(&dispositivo, cfg, canais, processador, ao_quadro, ao_erro)
        }
        SampleFormat::I16 => {
            montar::<i16>(&dispositivo, cfg, canais, processador, ao_quadro, ao_erro)
        }
        SampleFormat::I32 => {
            montar::<i32>(&dispositivo, cfg, canais, processador, ao_quadro, ao_erro)
        }
        SampleFormat::U16 => {
            montar::<u16>(&dispositivo, cfg, canais, processador, ao_quadro, ao_erro)
        }
        outro => {
            return Err(ErroMic::Bloqueado(format!(
                "formato {outro:?} não suportado"
            )));
        }
    }
    .map_err(|e| ErroMic::Bloqueado(e.to_string()))?;
    stream
        .play()
        .map_err(|e| ErroMic::Bloqueado(e.to_string()))?;
    Ok(Microfone {
        _fonte: Fonte::Aparelho(stream),
        nome,
    })
}

/// Para testes: toca um .wav em loop, em tempo real, como se fosse o microfone.
fn abrir_arquivo(
    caminho: std::path::PathBuf,
    filtro: bool,
    mut ao_quadro: impl FnMut(Quadro) + Send + 'static,
) -> Result<Microfone, ErroMic> {
    let mut leitor =
        hound::WavReader::open(&caminho).map_err(|e| ErroMic::Bloqueado(e.to_string()))?;
    let spec = leitor.spec();
    let canais = usize::from(spec.channels).max(1);
    let max = (1_i64 << (spec.bits_per_sample.max(1) - 1)) as f32;
    let amostras: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => leitor.samples::<f32>().filter_map(Result::ok).collect(),
        hound::SampleFormat::Int => leitor
            .samples::<i32>()
            .filter_map(Result::ok)
            .map(|s| s as f32 / max)
            .collect(),
    };
    let mono: Vec<f32> = amostras
        .chunks(canais)
        .map(|c| c.iter().sum::<f32>() / canais as f32)
        .collect();
    if mono.is_empty() {
        return Err(ErroMic::SemMicrofone);
    }
    let parar = Arc::new(AtomicBool::new(false));
    let parar2 = parar.clone();
    let taxa = spec.sample_rate;
    std::thread::spawn(move || {
        let mut proc = Processador::new(taxa, filtro);
        let bloco = (taxa / 100) as usize; // 10 ms
        let inicio = Instant::now();
        let mut pos = 0usize;
        let mut n = 0u32;
        while !parar2.load(Ordering::Relaxed) {
            let fim = (pos + bloco).min(mono.len());
            proc.alimentar(&mono[pos..fim], &mut ao_quadro);
            pos = if fim >= mono.len() { 0 } else { fim };
            n += 1;
            let alvo = inicio + Duration::from_millis(10) * n;
            std::thread::sleep(alvo.saturating_duration_since(Instant::now()));
        }
    });
    let nome = caminho
        .file_name()
        .map_or("arquivo".into(), |n| n.to_string_lossy().into_owned());
    Ok(Microfone {
        _fonte: Fonte::Arquivo(parar),
        nome,
    })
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
            mono.extend(
                dados
                    .chunks(canais)
                    .map(|c| c.iter().map(|s| f32::from_sample(*s)).sum::<f32>() / canais as f32),
            );
            processador.alimentar(&mono, &mut ao_quadro);
        },
        move |e| ao_erro(e.to_string()),
        None,
    )
}
