//! Ícone na bandeja do Windows, menu e o laço principal do programa.
//!
//! A janela da bandeja é invisível e vive na thread principal. Quando a
//! janela do app está aberta, o laço do eframe continua entregando as
//! mensagens dela (é a mesma thread), então o ícone funciona o tempo todo.

/// Classe da janela invisível (a segunda cópia do app procura por ela).
pub const CLASSE: &str = "LeagueToTalkBandeja";

#[cfg(windows)]
pub use imp::*;
#[cfg(windows)]
mod imp {
    use super::CLASSE;
    use crate::estado::Estado;
    use crate::icone::{self, EstadoIcone};
    use crate::sistema::w;
    use crate::{controle, ui};
    use nucleo::Modo;
    use std::mem::size_of;
    use std::ptr::{null, null_mut};
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::{
        NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
        Shell_NotifyIconW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    pub const WM_ABRIR: u32 = WM_APP + 10;
    pub const WM_SAIR: u32 = WM_APP + 13;
    const WM_ICONE: u32 = WM_APP + 11;
    const WM_ESTADO: u32 = WM_APP + 12;

    const ID_ABRIR: usize = 1;
    const ID_SAIR: usize = 2;
    const ID_MODO: usize = 100;

    static ESTADO: OnceLock<Estado> = OnceLock::new();
    static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
    static ICONES: [AtomicUsize; 3] = [
        AtomicUsize::new(0),
        AtomicUsize::new(0),
        AtomicUsize::new(0),
    ];

    /// Cria o ícone e roda até "Sair". `abrir_agora` mostra a janela logo de início.
    pub fn rodar(estado: Estado, abrir_agora: bool) {
        let _ = ESTADO.set(estado.clone());
        // SAFETY: Win32 padrão na thread principal; ponteiros vivos durante as chamadas.
        let hwnd = unsafe {
            TASKBAR_CREATED.store(
                RegisterWindowMessageW(w("TaskbarCreated").as_ptr()),
                Relaxed,
            );
            criar_icones();
            let inst = GetModuleHandleW(null());
            let classe = w(CLASSE);
            let wc = WNDCLASSW {
                lpfnWndProc: Some(proc_janela),
                hInstance: inst,
                lpszClassName: classe.as_ptr(),
                ..Default::default()
            };
            RegisterClassW(&wc);
            CreateWindowExW(
                0,
                classe.as_ptr(),
                classe.as_ptr(),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                inst,
                null(),
            )
        };
        if hwnd.is_null() {
            eprintln!("não deu para criar a janela da bandeja");
            return;
        }
        // SAFETY: janela recém-criada.
        unsafe { notificar(hwnd, NIM_ADD) };
        let h = hwnd as usize;
        estado.definir_bandeja(std::sync::Arc::new(move || {
            // SAFETY: PostMessage é seguro de qualquer thread.
            unsafe { PostMessageW(h as HWND, WM_ESTADO, 0, 0) };
        }));
        if abrir_agora {
            controle::pedir_abrir();
        }
        let mut msg = MSG::default();
        loop {
            if controle::sair() {
                break;
            }
            if controle::pegar_pedido_abrir() {
                ui::abrir(&estado);
                continue;
            }
            // SAFETY: laço de mensagens padrão.
            let r = unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) };
            if r == -1 {
                break;
            }
            if r == 0 {
                // O winit deixa um WM_QUIT na fila quando a janela fecha. Só o
                // nosso "Sair" encerra o programa; esse WM_QUIT é ignorado.
                continue;
            }
            // SAFETY: mensagem recém-lida.
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        // SAFETY: tira o ícone e destrói a janela nossa.
        unsafe {
            notificar(hwnd, NIM_DELETE);
            DestroyWindow(hwnd);
        }
    }

    fn estado_icone() -> EstadoIcone {
        let Some(e) = ESTADO.get() else {
            return EstadoIcone::Calado;
        };
        let d = e.dados();
        if d.vivo.apertada {
            EstadoIcone::Falando
        } else if d.vivo.envio_recusado || (d.config.modo == Modo::Voz && d.vivo.erro_mic.is_some())
        {
            EstadoIcone::Aviso
        } else {
            EstadoIcone::Calado
        }
    }

    fn dica() -> String {
        let Some(e) = ESTADO.get() else {
            return "League to Talk".into();
        };
        let d = e.dados();
        let estado = if d.vivo.apertada { "falando" } else { "calado" };
        format!(
            "League to Talk · {} · {estado}",
            ui::nome_modo(d.config.modo)
        )
    }

    unsafe fn criar_icones() {
        // SAFETY: só leitura de métrica do sistema.
        let lado = unsafe { GetSystemMetrics(SM_CXSMICON) }.max(16) as u32;
        for (i, e) in EstadoIcone::TODOS.iter().enumerate() {
            let rgba = icone::rgba(*e, lado);
            let bgra: Vec<u8> = rgba
                .chunks(4)
                .flat_map(|p| [p[2], p[1], p[0], p[3]])
                .collect();
            // Máscara AND zerada: o desenho todo vem do canal alfa.
            let mascara = vec![0u8; (lado as usize).div_ceil(16) * 2 * lado as usize];
            // SAFETY: buffers do tamanho certo para um ícone de 32 bits.
            let h = unsafe {
                CreateIcon(
                    GetModuleHandleW(null()),
                    lado as i32,
                    lado as i32,
                    1,
                    32,
                    mascara.as_ptr(),
                    bgra.as_ptr(),
                )
            };
            ICONES[i].store(h as usize, Relaxed);
        }
    }

    unsafe fn notificar(hwnd: HWND, operacao: u32) {
        let e = estado_icone();
        let i = EstadoIcone::TODOS.iter().position(|x| *x == e).unwrap_or(1);
        let mut d = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_ICONE,
            hIcon: ICONES[i].load(Relaxed) as HICON,
            ..Default::default()
        };
        for (dst, src) in d.szTip.iter_mut().zip(dica().encode_utf16().take(127)) {
            *dst = src;
        }
        // SAFETY: estrutura preenchida acima.
        unsafe { Shell_NotifyIconW(operacao, &d) };
    }

    unsafe fn menu(hwnd: HWND) {
        let Some(e) = ESTADO.get() else { return };
        let atual = e.dados().config.modo;
        // SAFETY: menu criado, mostrado e destruído aqui.
        unsafe {
            let m = CreatePopupMenu();
            for (i, modo) in Modo::TODOS.iter().enumerate() {
                let marca = if *modo == atual { MF_CHECKED } else { 0 };
                AppendMenuW(
                    m,
                    MF_STRING | marca,
                    ID_MODO + i,
                    w(ui::nome_modo(*modo)).as_ptr(),
                );
            }
            AppendMenuW(m, MF_SEPARATOR, 0, null());
            AppendMenuW(m, MF_STRING, ID_ABRIR, w("Abrir").as_ptr());
            AppendMenuW(m, MF_STRING, ID_SAIR, w("Sair").as_ptr());
            let mut p = POINT::default();
            GetCursorPos(&mut p);
            SetForegroundWindow(hwnd); // sem isto o menu não fecha ao clicar fora
            TrackPopupMenu(
                m,
                TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
                p.x,
                p.y,
                0,
                hwnd,
                null(),
            );
            PostMessageW(hwnd, WM_NULL, 0, 0);
            DestroyMenu(m);
        }
    }

    fn comando(id: usize) {
        let Some(e) = ESTADO.get() else { return };
        match id {
            ID_ABRIR => controle::pedir_abrir(),
            ID_SAIR => controle::pedir_sair(),
            _ if (ID_MODO..ID_MODO + Modo::TODOS.len()).contains(&id) => {
                let m = Modo::TODOS[id - ID_MODO];
                e.mudar_config(|c| c.modo = m);
                e.avisar_mudanca(true);
            }
            _ => {}
        }
    }

    unsafe extern "system" fn proc_janela(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            WM_ICONE => {
                match lp as u32 {
                    WM_LBUTTONUP => controle::alternar_janela(),
                    // SAFETY: janela nossa.
                    WM_RBUTTONUP => unsafe { menu(hwnd) },
                    _ => {}
                }
                acordar_janela();
                0
            }
            WM_ABRIR => {
                controle::pedir_abrir();
                acordar_janela();
                0
            }
            WM_SAIR | WM_ENDSESSION => {
                // `league-to-talk.exe --sair` ou o Windows desligando: sai soltando a tecla.
                if msg == WM_SAIR || wp != 0 {
                    controle::pedir_sair();
                    acordar_janela();
                    // SAFETY: mensagem vazia para destravar o GetMessage.
                    unsafe { PostMessageW(hwnd, WM_NULL, 0, 0) };
                }
                0
            }
            WM_ESTADO => {
                // SAFETY: janela nossa.
                unsafe { notificar(hwnd, NIM_MODIFY) };
                0
            }
            WM_COMMAND => {
                comando(wp & 0xFFFF);
                acordar_janela();
                0
            }
            // O Explorer reiniciou e levou os ícones junto.
            _ if msg == TASKBAR_CREATED.load(Relaxed) => {
                // SAFETY: janela nossa.
                unsafe { notificar(hwnd, NIM_ADD) };
                0
            }
            // SAFETY: repassa ao padrão.
            _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
        }
    }

    /// Se a janela do app estiver aberta, faz o eframe olhar os pedidos.
    fn acordar_janela() {
        if let Some(e) = ESTADO.get() {
            e.avisar_mudanca(false);
        }
    }
}

#[cfg(not(windows))]
pub use casca::*;
#[cfg(not(windows))]
mod casca {
    use crate::estado::Estado;
    use crate::{controle, ui};

    pub const WM_ABRIR: u32 = 0;
    pub const WM_SAIR: u32 = 0;

    /// Sem bandeja fora do Windows: abre a janela uma vez e sai quando fechar.
    pub fn rodar(estado: Estado, _abrir_agora: bool) {
        ui::abrir(&estado);
        controle::pedir_sair();
    }
}
