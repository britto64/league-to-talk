//! A parte do Windows.
//!
//! A escuta usa Raw Input com `RIDEV_INPUTSINK`: o Windows nos conta cada
//! tecla e botão, mesmo com o LoL na frente, sem gancho de teclado e sem
//! poder bloquear nada. A janela da escuta é invisível e vive na thread que
//! chamou [`Escuta::criar`]; essa thread precisa rodar [`esperar`] em loop.

use crate::{EventoTecla, Tecla};
use std::cell::RefCell;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyNameTextW, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MOUSEEVENTF_MIDDLEDOWN,
    MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT, SendInput, VIRTUAL_KEY,
};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, GetRegisteredRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE,
    RAWINPUTHEADER, RID_INPUT, RIDEV_INPUTSINK, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
    RegisterRawInputDevices,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClassNameW,
    GetForegroundWindow, GetWindowThreadProcessId, MSG, MsgWaitForMultipleObjects, PM_REMOVE,
    PeekMessageW, PostMessageW, QS_ALLINPUT, RegisterClassW, TranslateMessage, WM_APP, WM_INPUT,
    WM_QUIT, WNDCLASSW, WS_EX_TOOLWINDOW,
};

const RI_KEY_BREAK: u16 = 1;
const RI_KEY_E0: u16 = 2;
/// Mensagem vazia só para acordar a thread.
const WM_ACORDAR: u32 = WM_APP + 0x40;

type AoEvento = Box<dyn FnMut(EventoTecla)>;

thread_local! {
    static AO_EVENTO: RefCell<Option<AoEvento>> = const { RefCell::new(None) };
}

fn texto(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Para testes no Wine: aceitar teclas enviadas por outro programa.
fn aceitar_injetado() -> bool {
    std::env::var_os("LTT_ACEITAR_INJETADO").is_some()
}

pub(crate) fn nome_do_sistema(scan: u16, estendida: bool) -> Option<String> {
    if scan == 0 {
        return None;
    }
    let lparam = (i32::from(scan) << 16) | if estendida { 1 << 24 } else { 0 };
    let mut buf = [0u16; 64];
    // SAFETY: `buf` é válido para 64 u16 e o tamanho passado é o mesmo.
    let n = unsafe { GetKeyNameTextW(lparam, buf.as_mut_ptr(), buf.len() as i32) };
    (n > 0).then(|| String::from_utf16_lossy(&buf[..n as usize]))
}

/// A escuta de teclas. Soltar este valor fecha a janela invisível.
#[derive(Debug)]
pub struct Escuta {
    hwnd: HWND,
}

impl Escuta {
    /// Cria a janela invisível nesta thread e começa a ouvir.
    pub fn criar(ao_evento: Box<dyn FnMut(EventoTecla)>) -> Result<Self, String> {
        let classe = texto("LeagueToTalkEscuta");
        // SAFETY: chamadas Win32 com ponteiros para buffers vivos durante a chamada.
        let hwnd = unsafe {
            let instancia = GetModuleHandleW(null());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(proc_janela),
                hInstance: instancia,
                lpszClassName: classe.as_ptr(),
                ..Default::default()
            };
            RegisterClassW(&wc);
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                classe.as_ptr(),
                classe.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instancia,
                null(),
            )
        };
        if hwnd.is_null() {
            return Err("não deu para criar a janela de teclas".into());
        }
        AO_EVENTO.with(|c| *c.borrow_mut() = Some(ao_evento));
        let escuta = Escuta { hwnd };
        if !escuta.registrar() {
            return Err("o Windows recusou o Raw Input".into());
        }
        Ok(escuta)
    }

    fn registrar(&self) -> bool {
        let dispositivos = [
            RAWINPUTDEVICE {
                usUsagePage: 1,
                usUsage: 6,
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: self.hwnd,
            },
            RAWINPUTDEVICE {
                usUsagePage: 1,
                usUsage: 2,
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: self.hwnd,
            },
        ];
        // SAFETY: array válido com o tamanho certo de cada item.
        unsafe {
            RegisterRawInputDevices(
                dispositivos.as_ptr(),
                dispositivos.len() as u32,
                size_of::<RAWINPUTDEVICE>() as u32,
            ) != 0
        }
    }

    /// A janela do app (winit) registra o Raw Input para ela quando nasce.
    /// Isto confere se ainda somos nós que recebemos e registra de novo se não.
    pub fn conferir_registro(&self) {
        let mut lista = [RAWINPUTDEVICE::default(); 8];
        let mut n = lista.len() as u32;
        // SAFETY: `lista` tem `n` itens; o Windows escreve no máximo `n`.
        let lidos = unsafe {
            GetRegisteredRawInputDevices(
                lista.as_mut_ptr(),
                &mut n,
                size_of::<RAWINPUTDEVICE>() as u32,
            )
        };
        let nossos = if lidos == u32::MAX {
            0
        } else {
            lista[..lidos as usize]
                .iter()
                .filter(|d| {
                    d.usUsagePage == 1
                        && d.hwndTarget == self.hwnd
                        && d.dwFlags & RIDEV_INPUTSINK != 0
                })
                .count()
        };
        if nossos < 2 {
            self.registrar();
        }
    }

    /// Algo que outra thread pode usar para acordar esta.
    pub fn acordador(&self) -> Acordador {
        Acordador(self.hwnd as isize)
    }
}

impl Drop for Escuta {
    fn drop(&mut self) {
        AO_EVENTO.with(|c| c.borrow_mut().take());
        // SAFETY: a janela foi criada por nós nesta thread.
        unsafe { DestroyWindow(self.hwnd) };
    }
}

/// Acorda a thread da escuta a partir de outra thread.
#[derive(Debug, Clone, Copy)]
pub struct Acordador(isize);

impl Acordador {
    pub fn acordar(&self) {
        // SAFETY: PostMessageW é seguro de chamar de qualquer thread; janela morta só faz falhar.
        unsafe { PostMessageW(self.0 as HWND, WM_ACORDAR, 0, 0) };
    }
}

/// Processa mensagens até `ms` milissegundos ou até alguém acordar a thread.
/// Devolve `false` se recebeu pedido de sair.
pub fn esperar(ms: u32) -> bool {
    // SAFETY: espera sem handles; o Windows acorda com mensagem ou tempo.
    unsafe { MsgWaitForMultipleObjects(0, null(), 0, ms, QS_ALLINPUT) };
    let mut msg = MSG::default();
    // SAFETY: `msg` vive durante o loop; mensagens desta thread.
    unsafe {
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                return false;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    true
}

unsafe extern "system" fn proc_janela(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_INPUT
        && let Some(ev) = ler_raw_input(lparam as HRAWINPUT)
    {
        AO_EVENTO.with(|c| {
            if let Ok(mut f) = c.try_borrow_mut()
                && let Some(f) = f.as_mut()
            {
                f(ev);
            }
        });
    }
    // SAFETY: repassa ao padrão do Windows os mesmos argumentos recebidos.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

fn ler_raw_input(h: HRAWINPUT) -> Option<EventoTecla> {
    let mut dado = RAWINPUT::default();
    let mut tamanho = size_of::<RAWINPUT>() as u32;
    // SAFETY: `dado` tem `tamanho` bytes; teclado e mouse cabem em RAWINPUT.
    let lido = unsafe {
        GetRawInputData(
            h,
            RID_INPUT,
            (&mut dado as *mut RAWINPUT).cast::<c_void>(),
            &mut tamanho,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if lido == u32::MAX || lido == 0 {
        return None;
    }
    // Tecla enviada por programa (inclusive a nossa F13) vem sem aparelho.
    if dado.header.hDevice.is_null() && !aceitar_injetado() {
        return None;
    }
    match dado.header.dwType {
        RIM_TYPEKEYBOARD => {
            // SAFETY: o tipo diz que a união é de teclado.
            let k = unsafe { dado.data.keyboard };
            if k.VKey == 0xFF {
                return None; // parte falsa de sequências como Pause
            }
            let tecla = Tecla::Teclado {
                scan: k.MakeCode,
                estendida: k.Flags & RI_KEY_E0 != 0,
                vk: k.VKey,
            };
            Some(if k.Flags & RI_KEY_BREAK != 0 {
                EventoTecla::Subiu(tecla)
            } else {
                EventoTecla::Desceu(tecla)
            })
        }
        RIM_TYPEMOUSE => {
            // SAFETY: o tipo diz que a união é de mouse.
            let b = unsafe { dado.data.mouse.Anonymous.Anonymous.usButtonFlags };
            botao_do_mouse(b)
        }
        _ => None,
    }
}

/// Um evento de mouse pode trazer mais de um botão; pegamos o primeiro.
fn botao_do_mouse(flags: u16) -> Option<EventoTecla> {
    const PARES: [(u16, u16, u8); 5] = [
        (0x1, 0x2, 1),
        (0x4, 0x8, 2),
        (0x10, 0x20, 3),
        (0x40, 0x80, 4),
        (0x100, 0x200, 5),
    ];
    PARES.iter().find_map(|&(desce, sobe, n)| {
        if flags & desce != 0 {
            Some(EventoTecla::Desceu(Tecla::Mouse(n)))
        } else if flags & sobe != 0 {
            Some(EventoTecla::Subiu(Tecla::Mouse(n)))
        } else {
            None
        }
    })
}

/// Aperta ou solta a tecla. Devolve se o Windows aceitou.
pub fn enviar(tecla: Tecla, apertar: bool) -> bool {
    let entrada = match tecla {
        Tecla::Teclado {
            scan,
            estendida,
            vk,
        } => {
            // Mandamos o código virtual E o físico: jogo que lê pelo nome da tecla
            // (mensagens, GetAsyncKeyState) vê a F13, e jogo que lê Raw Input vê o
            // scan code. Só sem código virtual caímos no modo "só scan code".
            let mut flags = if apertar { 0 } else { KEYEVENTF_KEYUP };
            if estendida {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            let (wvk, wscan) = if vk != 0 {
                (vk as VIRTUAL_KEY, scan)
            } else {
                flags |= KEYEVENTF_SCANCODE;
                (0, scan)
            };
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: wvk,
                        wScan: wscan,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            }
        }
        Tecla::Mouse(n) => {
            let (flags, dados) = match (n, apertar) {
                (3, true) => (MOUSEEVENTF_MIDDLEDOWN, 0),
                (3, false) => (MOUSEEVENTF_MIDDLEUP, 0),
                (4 | 5, true) => (MOUSEEVENTF_XDOWN, u32::from(n - 3)),
                (4 | 5, false) => (MOUSEEVENTF_XUP, u32::from(n - 3)),
                _ => return false, // clique esquerdo/direito: nunca
            };
            INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: dados,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            }
        }
    };
    // SAFETY: um INPUT válido e o tamanho certo.
    unsafe { SendInput(1, &entrada, size_of::<INPUT>() as i32) == 1 }
}

/// A janela da frente é a partida do LoL?
pub fn lol_na_frente() -> bool {
    // SAFETY: só leitura de dados da janela da frente.
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return false;
    }
    static CLASSE_LOL: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let classe_lol = CLASSE_LOL.get_or_init(|| {
        std::env::var("LTT_JANELA_LOL").unwrap_or_else(|_| "RiotWindowClass".into())
    });
    let mut buf = [0u16; 128];
    // SAFETY: buffer de 128 u16.
    let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if n > 0 && String::from_utf16_lossy(&buf[..n as usize]) == *classe_lol {
        return true;
    }
    nome_do_processo(hwnd).is_some_and(|p| p.eq_ignore_ascii_case("League of Legends.exe"))
}

fn nome_do_processo(hwnd: HWND) -> Option<String> {
    let mut pid = 0u32;
    // SAFETY: `pid` é válido.
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    if pid == 0 {
        return None;
    }
    // SAFETY: abrimos só para ler o nome e fechamos logo depois.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 512];
        let mut n = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut n) != 0;
        CloseHandle(h);
        ok.then(|| {
            let caminho = String::from_utf16_lossy(&buf[..n as usize]);
            caminho
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or_default()
                .to_owned()
        })
    }
}
