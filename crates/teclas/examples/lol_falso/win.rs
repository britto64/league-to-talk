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
    // Posição e tamanho: LOL_FALSO_RET="x,y,largura,altura" (padrão 40,40,640,400).
    let ret: Vec<i32> = std::env::var("LOL_FALSO_RET")
        .ok()
        .map(|v| v.split(',').filter_map(|n| n.trim().parse().ok()).collect())
        .filter(|v: &Vec<i32>| v.len() == 4)
        .unwrap_or_else(|| vec![40, 40, 640, 400]);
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
            ret[0],
            ret[1],
            ret[2],
            ret[3],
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
                // SAFETY: janela nossa.
                unsafe { InvalidateRect(hwnd, null(), 1) };
            }
            0
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            // Desenho genérico de "jogo": fundo escuro, círculo do microfone e uma frase.
            // A cor segue o estado global da F13 (vale mesmo com outra janela na frente).
            let falando = ASYNC.get() || APERTADA.get();
            // SAFETY: pintura padrão da janela, objetos GDI criados e apagados aqui.
            unsafe {
                let dc = BeginPaint(hwnd, &mut ps);
                let mut r = RECT::default();
                GetClientRect(hwnd, &mut r);
                let fundo = CreateSolidBrush(if falando { 0x00402A2E } else { 0x00261C18 }); // BGR
                FillRect(dc, &r, fundo);
                DeleteObject(fundo);
                SetBkMode(dc, TRANSPARENT as i32);
                let fonte = |tam: i32, peso: i32| {
                    CreateFontW(tam, 0, 0, 0, peso, 0, 0, 0, 0, 0, 0, 4, 0, w("Tahoma").as_ptr())
                };
                // Canto: "partida simulada".
                let f1 = fonte(16, 400);
                let velha = SelectObject(dc, f1);
                SetTextColor(dc, 0x00A0A0A0);
                let mut canto = RECT { left: 16, top: 12, right: r.right, bottom: 40 };
                let mut t = w("LoL · partida simulada");
                DrawTextW(dc, t.as_mut_ptr(), -1, &mut canto, DT_LEFT | DT_SINGLELINE);
                // Círculo do microfone.
                let cx = r.right / 2;
                let cy = r.bottom / 2 - 20;
                let raio = 46;
                let pincel = CreateSolidBrush(if falando { 0x00ED80BE } else { 0x00444444 });
                let antigo_p = SelectObject(dc, pincel);
                let antiga_c = SelectObject(dc, GetStockObject(NULL_PEN));
                Ellipse(dc, cx - raio, cy - raio, cx + raio, cy + raio);
                SelectObject(dc, antigo_p);
                SelectObject(dc, antiga_c);
                DeleteObject(pincel);
                // Microfone desenhado com retângulos arredondados.
                let branco = CreateSolidBrush(if falando { 0x001C1C1C } else { 0x00FFFFFF });
                let ap = SelectObject(dc, branco);
                let ac = SelectObject(dc, GetStockObject(NULL_PEN));
                RoundRect(dc, cx - 11, cy - 26, cx + 11, cy + 10, 22, 22);
                Rectangle(dc, cx - 2, cy + 14, cx + 2, cy + 26);
                Rectangle(dc, cx - 12, cy + 24, cx + 12, cy + 28);
                SelectObject(dc, ap);
                SelectObject(dc, ac);
                DeleteObject(branco);
                // A frase.
                let f2 = fonte(26, 700);
                SelectObject(dc, f2);
                SetTextColor(dc, if falando { 0x00ED80BE } else { 0x00B0B0B0 });
                let mut linha = RECT { left: 0, top: cy + raio + 18, right: r.right, bottom: cy + raio + 56 };
                let mut txt = w(if falando { "Seu time está te ouvindo" } else { "Microfone fechado" });
                DrawTextW(dc, txt.as_mut_ptr(), -1, &mut linha, DT_CENTER | DT_SINGLELINE);
                SelectObject(dc, velha);
                DeleteObject(f1);
                DeleteObject(f2);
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
