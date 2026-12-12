//! Conversa com o Windows: uma cópia só, abrir com o Windows, área livre da
//! tela e abrir as configurações de privacidade do microfone.

/// Área livre da tela principal (sem a barra de tarefas), em pixels físicos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub largura: f32,
    pub altura: f32,
}

#[cfg(windows)]
mod imp {
    use super::Area;
    use std::ffi::{OsStr, OsString};
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, ERROR_SUCCESS, GetLastError, RECT};
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
    };
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, PostMessageW, SPI_GETWORKAREA, SW_SHOWNORMAL, SystemParametersInfoW,
    };

    const CHAVE_RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const NOME_RUN: &str = "LeagueToTalk";
    /// Nome usado pela versão 0.1.0 ("Voz LoL").
    const NOME_RUN_ANTIGO: &str = "VozLoL";

    pub(crate) fn w(s: impl AsRef<OsStr>) -> Vec<u16> {
        s.as_ref().encode_wide().chain(Some(0)).collect()
    }

    /// Devolve `false` se já existe outra cópia aberta. Nesse caso pede a ela
    /// para abrir a janela, ou para sair (`sair = true`).
    pub fn primeira_copia(sair: bool) -> bool {
        // SAFETY: o mutex fica aberto até o processo acabar, de propósito.
        unsafe {
            CreateMutexW(null(), 0, w("Local\\LeagueToTalk").as_ptr());
            if GetLastError() != ERROR_ALREADY_EXISTS {
                return true;
            }
            let janela = FindWindowW(w(crate::bandeja::CLASSE).as_ptr(), null());
            if !janela.is_null() {
                let pedido = if sair {
                    crate::bandeja::WM_SAIR
                } else {
                    crate::bandeja::WM_ABRIR
                };
                PostMessageW(janela, pedido, 0, 0);
            }
            false
        }
    }

    pub fn iniciar_com_windows() -> bool {
        // SAFETY: só pergunta se o valor existe.
        unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w(CHAVE_RUN).as_ptr(),
                w(NOME_RUN).as_ptr(),
                RRF_RT_REG_SZ,
                null_mut(),
                null_mut(),
                null_mut(),
            ) == ERROR_SUCCESS
        }
    }

    /// Quem ligou "abrir com o Windows" na 0.1.0 tem uma entrada com o nome
    /// antigo apontando para o .exe antigo: troca pela entrada nova.
    pub fn migrar_inicio_antigo() {
        let chave = w(CHAVE_RUN);
        let antigo = w(NOME_RUN_ANTIGO);
        // SAFETY: só a chave Run do próprio usuário.
        let existia = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                chave.as_ptr(),
                antigo.as_ptr(),
                RRF_RT_REG_SZ,
                null_mut(),
                null_mut(),
                null_mut(),
            ) == ERROR_SUCCESS
        };
        if existia {
            // SAFETY: idem.
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, chave.as_ptr(), antigo.as_ptr()) };
            definir_iniciar_com_windows(true);
        }
    }

    pub fn definir_iniciar_com_windows(ligado: bool) {
        let chave = w(CHAVE_RUN);
        let nome = w(NOME_RUN);
        // SAFETY: chave do próprio usuário; o texto vive durante a chamada.
        unsafe {
            if ligado {
                let mut cmd = OsString::from("\"");
                cmd.push(std::env::current_exe().unwrap_or_default());
                cmd.push("\" --bandeja");
                let cmd = w(cmd);
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    chave.as_ptr(),
                    nome.as_ptr(),
                    REG_SZ,
                    cmd.as_ptr().cast(),
                    (cmd.len() * 2) as u32,
                );
            } else {
                RegDeleteKeyValueW(HKEY_CURRENT_USER, chave.as_ptr(), nome.as_ptr());
            }
        }
    }

    pub fn area_livre() -> Option<Area> {
        let mut r = RECT::default();
        // SAFETY: `r` recebe a área de trabalho.
        let ok =
            unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut r as *mut RECT).cast(), 0) }
                != 0;
        ok.then(|| Area {
            x: r.left as f32,
            y: r.top as f32,
            largura: (r.right - r.left) as f32,
            altura: (r.bottom - r.top) as f32,
        })
    }

    /// Escala da tela (1,0 = 96 dpi; 1,25 = 125%).
    pub fn escala() -> f32 {
        // SAFETY: só leitura.
        let dpi = unsafe { windows_sys::Win32::UI::HiDpi::GetDpiForSystem() };
        if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 }
    }

    /// O Windows está com "mostrar animações" ligado?
    pub fn animacoes_ligadas() -> bool {
        let mut v: windows_sys::core::BOOL = 1;
        // SAFETY: `v` recebe um BOOL.
        let ok = unsafe {
            SystemParametersInfoW(
                windows_sys::Win32::UI::WindowsAndMessaging::SPI_GETCLIENTAREAANIMATION,
                0,
                (&mut v as *mut windows_sys::core::BOOL).cast(),
                0,
            )
        } != 0;
        !ok || v != 0
    }

    /// Cantos redondos de verdade no Windows 11 (no 10, nada muda).
    pub fn arredondar_janela(cc: &eframe::CreationContext<'_>) {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows_sys::Win32::Graphics::Dwm::{
            DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
        };
        let Ok(h) = cc.window_handle() else { return };
        if let RawWindowHandle::Win32(w) = h.as_raw() {
            let pref = DWMWCP_ROUND;
            // SAFETY: HWND vivo da janela recém-criada; valor de 4 bytes.
            unsafe {
                DwmSetWindowAttribute(
                    w.hwnd.get() as _,
                    DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                    (&pref as *const i32).cast(),
                    4,
                );
            }
        }
    }

    pub fn abrir_privacidade_microfone() {
        // SAFETY: abre um link de configurações do próprio Windows.
        unsafe {
            ShellExecuteW(
                null_mut(),
                w("open").as_ptr(),
                w("ms-settings:privacy-microphone").as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            );
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Area;
    pub fn primeira_copia(_sair: bool) -> bool {
        true
    }
    pub fn iniciar_com_windows() -> bool {
        false
    }
    pub fn definir_iniciar_com_windows(_ligado: bool) {}
    pub fn migrar_inicio_antigo() {}
    pub fn area_livre() -> Option<Area> {
        None
    }
    pub fn abrir_privacidade_microfone() {}
    pub fn escala() -> f32 {
        1.0
    }
    pub fn animacoes_ligadas() -> bool {
        std::env::var_os("LTT_SEM_ANIMACAO").is_none()
    }
    pub fn arredondar_janela(_cc: &eframe::CreationContext<'_>) {}
}

pub use imp::*;
