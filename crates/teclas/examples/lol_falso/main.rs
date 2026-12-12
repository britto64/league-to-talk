//! "LoL falso" para testes no Wine: uma janela com a mesma classe da partida
//! (RiotWindowClass) que anota cada vez que a F13 desce ou sobe, por três
//! caminhos (mensagem de tecla, Raw Input e GetAsyncKeyState), e fica roxa
//! enquanto a F13 está apertada.

#[cfg(windows)]
mod win;

fn main() {
    #[cfg(windows)]
    win::main();
    #[cfg(not(windows))]
    eprintln!("só roda no Windows (ou no Wine)");
}
