# Voz LoL

App de bandeja do Windows, em Rust, que segura a tecla de "apertar para falar" do chat de voz do LoL: liga e desliga, segura para calar, sempre aberto ou pela voz. Para quem vai usar: [dist/LEIA-ME.txt](dist/LEIA-ME.txt). O plano completo está em [PLANO.md](PLANO.md).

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
./build-windows.sh -p voz-lol
```

Sai em `target/x86_64-pc-windows-gnu/release/voz-lol.exe`. A cópia para entregar fica em `dist/`.

## Testes

```bash
cargo test --workspace          # 32 testes de unidade
testes/wine-app.sh              # 13 conferências: os 4 modos contra um "LoL falso"
testes/wine-ui.sh               # janela, bandeja, menu, --sair
testes/wine-atalho.sh           # botão ▶ (gravar o atalho no LoL)
testes/wine-guia.sh             # o guia da primeira vez, com o LoL falso aberto
testes/guia-linux.sh            # prints de cada passo do guia (versão Linux)
testes/medir.sh                 # CPU, memória, bipe
```

Tudo roda numa tela virtual (Xvfb), sem aparecer no monitor. Os testes do Wine precisam dos exemplos do crate `teclas`: `./build-windows.sh -p teclas --examples`.

Variáveis só para teste: `VOZLOL_AUDIO_ARQUIVO` (um .wav no lugar do microfone), `VOZLOL_PASTA` (pasta da config), `VOZLOL_FICAR_ABERTA` (a janela não fecha ao perder o foco), `VOZLOL_JANELA_LOL` (classe da janela tratada como o LoL), `VOZLOL_ACEITAR_INJETADO` (aceitar teclas enviadas por programa), `VOZLOL_DEPURAR_QUADROS`.

## O que ainda não foi provado

Tudo abaixo depende de um Windows de verdade com o LoL aberto:

1. O LoL aceitar a F13 enviada por programa (com o Vanguard ligado).
2. O LoL aceitar a F13 como atalho do "apertar para falar".
3. O Windows Defender não apagar o `.exe` (ele não tem assinatura).
4. CPU e memória com a janela aberta numa placa de vídeo de verdade. No Wine com desenho por software deu 70% de um núcleo e 291 MB, mas isso é o OpenGL por software. Parado na bandeja deu 0% e 49 MB, contando o próprio Wine.
5. A janela fechar sozinha ao clicar fora dela (a tela virtual não tem gerenciador de janelas).
6. Microfone de verdade no Windows. Nos testes, o microfone foi um arquivo de fala sintética.
