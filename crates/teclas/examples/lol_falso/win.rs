use std::cell::Cell;
use std::ffi::c_void;
use std::io::Write;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::time::Instant;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::Input::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const VK_F13: u32 = 0x7C;

thread_local! {
    static INICIO: Instant = Instant::now();
    static APERTADA: Cell<bool> = const { Cell::new(false) };
    static ASYNC: Cell<bool> = const { Cell::new(false) };
}

fn log(msg: &str) {
    let t = INICIO.with(|i| i.elapsed().as_secs_f64() * 1000.0);
    println!("{t:9.1} ms  {msg}");
    let _ = std::io::stdout().flush();
}

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub fn main() {
    INICIO.with(|_| ());
    let classe = w("RiotWindowClass");
    let titulo = w("League of Legends (TM) Client - falso");
    // SAFETY: Win32 padrão, ponteiros vivos durante as chamadas.
    unsafe {
        let inst = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc_janela),
            hInstance: inst,
            lpszClassName: classe.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..Default::default()
        };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(
            0,
            classe.as_ptr(),
            titulo.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            40,
            40,
            640,
            400,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        let rid = [RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 6,
            dwFlags: 0,
            hwndTarget: hwnd,
        }];
        RegisterRawInputDevices(rid.as_ptr(), 1, size_of::<RAWINPUTDEVICE>() as u32);
        SetTimer(hwnd, 1, 10, None);
        log("pronto");
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn proc_janela(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP => {
            let scan = (lp >> 16) & 0xFF;
            let desceu = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let repeticao = desceu && (lp >> 30) & 1 == 1;
            if !repeticao {
                log(&format!(
                    "mensagem {} vk={:#04x} scan={scan:#04x}",
                    if desceu { "DESCE" } else { "SOBE " },
                    wp
                ));
            }
            if wp as u32 == VK_F13 && APERTADA.get() != desceu {
                APERTADA.set(desceu);
                // SAFETY: janela nossa.
                unsafe { InvalidateRect(hwnd, null(), 1) };
            }
            0
        }
        WM_INPUT => {
            let mut dado = RAWINPUT::default();
            let mut tam = size_of::<RAWINPUT>() as u32;
            // SAFETY: buffer do tamanho de RAWINPUT.
            let n = unsafe {
                GetRawInputData(
                    lp as HRAWINPUT,
                    RID_INPUT,
                    (&mut dado as *mut RAWINPUT).cast::<c_void>(),
                    &mut tam,
                    size_of::<RAWINPUTHEADER>() as u32,
                )
            };
            if n != u32::MAX && dado.header.dwType == RIM_TYPEKEYBOARD {
                // SAFETY: tipo teclado.
                let k = unsafe { dado.data.keyboard };
                log(&format!(
                    "rawinput {} vk={:#04x} scan={:#04x}",
                    if k.Flags & 1 == 0 { "DESCE" } else { "SOBE " },
                    k.VKey,
                    k.MakeCode
                ));
            }
            // SAFETY: repassa ao padrão.
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_TIMER => {
            // SAFETY: leitura do estado da tecla.
            let agora = unsafe { GetAsyncKeyState(VK_F13 as i32) } as u16 & 0x8000 != 0;
            if agora != ASYNC.get() {
                ASYNC.set(agora);
                log(&format!(
                    "async F13 {}",
                    if agora { "DESCE" } else { "SOBE " }
                ));
            }
            0
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            // SAFETY: pintura padrão da janela.
            unsafe {
                let dc = BeginPaint(hwnd, &mut ps);
                let cor = if APERTADA.get() {
                    0x00ED80BE
                } else {
                    0x00505050
                }; // BGR
                let pincel = CreateSolidBrush(cor);
                FillRect(dc, &ps.rcPaint, pincel);
                DeleteObject(pincel);
                EndPaint(hwnd, &ps);
            }
            0
        }
        WM_DESTROY => {
            // SAFETY: encerra o loop.
            unsafe { PostQuitMessage(0) };
            0
        }
        // SAFETY: repassa ao padrão.
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}
