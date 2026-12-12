# League to Talk

**[⬇ Download (Windows, test build)](https://github.com/britto64/league-to-talk/releases)** · [Report a problem / Avisar um problema](https://github.com/britto64/league-to-talk/issues/new)

**Push-to-talk macro for League of Legends voice chat.** LoL's team voice only has push-to-talk, and holding a key in the middle of a teamfight gets in the way. League to Talk is a small Windows tray app that holds the LoL push-to-talk key for you:

- **Toggle**: tap once to open the mic, tap again to close it.
- **Push-to-mute**: mic always open, hold your key to mute.
- **Always on**: open mic, one key to mute/unmute.
- **Voice activation (VAD)**: the mic opens when you speak, with a level meter to set the threshold and an RNNoise filter that ignores keyboard and mouse clicks.

![League to Talk in use: toggle, push-to-mute and voice activation, with a simulated LoL window turning purple while your team hears you](docs/uso.gif)

Portable `.exe`, no install, no admin rights, no keyboard hook, no internet. It never touches the game: it only presses the key you bound to push-to-talk (F13 by default, a key no keyboard has) and only while the match is in front. Written in Rust (egui, cpal, nnnoiseless, Raw Input + SendInput).

Keywords: LoL voice chat macro, League of Legends push to talk, LoL PTT toggle, open mic, voice activation, voice activated push to talk, push to mute, LoL team voice, Riot voice chat, hotkey, Windows.

---

**Macro de voz do LoL (PT-BR).** O chat de voz do LoL só tem "apertar para falar". O League to Talk aperta essa tecla por você: liga e desliga com um toque, segura para calar, deixa aberto o tempo todo ou abre sozinho quando você fala (ativação por voz). Guia para quem vai usar: [dist/LEIA-ME.txt](dist/LEIA-ME.txt).

O guia da primeira vez, de ponta a ponta:

![Guia da primeira vez](docs/guia.gif)

![O guia passo a passo e os ajustes](dist/prints-guia.png)

## Para quem quer mexer no código

## Partes

| Pasta | O que faz |
|---|---|
| `crates/nucleo` | Regras dos 4 modos e detecção de voz. Puro Rust, sem Windows |
| `crates/audio` | Microfone (cpal/WASAPI), volume a cada 10 ms, filtro de ruído (RNNoise) |
| `crates/teclas` | Raw Input (ler a sua tecla), SendInput (apertar a do LoL), "o LoL está na frente?" |
| `crates/app` | Motor (thread), bandeja, janela (egui), configuração, sons, `.exe` |
| `ferramentas/xteste` | Aperta teclas e tira prints numa tela virtual (Xvfb), só para testes |
| `testes/` | Testes de ponta a ponta no Wine |

## Gerar o .exe (no Arch)

```bash
./build-windows.sh -p league-to-talk
```

Sai em `target/x86_64-pc-windows-gnu/release/league-to-talk.exe`.

## Testes

```bash
cargo test --workspace          # 32 testes de unidade
testes/wine-app.sh              # 13 conferências: os 4 modos contra um "LoL falso"
testes/wine-ui.sh               # janela, bandeja, menu, --sair
testes/wine-atalho.sh           # botão ▶ (gravar o atalho no LoL)
testes/wine-guia.sh             # o guia da primeira vez, com o LoL falso aberto
testes/guia-linux.sh            # prints de cada passo do guia (versão Linux)
testes/wine-migracao.sh         # quem tinha a 0.1.0 ("Voz LoL") mantém a config
testes/medir.sh                 # CPU, memória, bipe
testes/gif/guia.sh              # grava o GIF do guia  (montar: testes/gif/montar.py)
testes/gif/uso.sh               # grava o GIF do uso normal
```

Tudo roda numa tela virtual (Xvfb), sem aparecer no monitor. Os testes do Wine precisam dos exemplos do crate `teclas`: `./build-windows.sh -p teclas --examples`.

Variáveis só para teste: `LTT_AUDIO_ARQUIVO` (um .wav no lugar do microfone), `LTT_PASTA` (pasta da config), `LTT_FICAR_ABERTA` (a janela não fecha ao perder o foco), `LTT_JANELA_LOL` (classe da janela tratada como o LoL), `LTT_ACEITAR_INJETADO` (aceitar teclas enviadas por programa), `LTT_DEPURAR_QUADROS`.

## O que ainda não foi provado

Tudo abaixo depende de um Windows de verdade com o LoL aberto:

1. O LoL aceitar a F13 enviada por programa (com o Vanguard ligado).
2. O LoL aceitar a F13 como atalho do "apertar para falar".
3. O Windows Defender não apagar o `.exe` (ele não tem assinatura).
4. CPU e memória com a janela aberta numa placa de vídeo de verdade. No Wine com desenho por software deu 70% de um núcleo e 291 MB, mas isso é o OpenGL por software. Parado na bandeja deu 0% e 49 MB, contando o próprio Wine.
5. A janela fechar sozinha ao clicar fora dela (a tela virtual não tem gerenciador de janelas).
6. Microfone de verdade no Windows. Nos testes, o microfone foi um arquivo de fala sintética.
