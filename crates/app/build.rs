//! Ícone, versão e manifesto dentro do .exe (o que o Explorer e o Windows leem).
//! Precisa do `llvm-rc`; sem ele o app compila igual, só que sem esses dados.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    let raiz = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let ico = raiz.join("assets/league-to-talk.ico");
    let manifesto = raiz.join("assets/league-to-talk.manifest");
    println!("cargo:rerun-if-changed={}", ico.display());
    println!("cargo:rerun-if-changed={}", manifesto.display());
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let versao = std::env::var("CARGO_PKG_VERSION").unwrap();
    let mut partes: Vec<u32> = versao.split('.').filter_map(|p| p.parse().ok()).collect();
    partes.resize(4, 0);
    let numeros = partes
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let rc = out.join("league-to-talk.rc");
    let res = out.join("league-to-talk.res");
    let texto = format!(
        r#"1 ICON "{ico}"
1 24 "{manifesto}"
1 VERSIONINFO
FILEVERSION {numeros}
PRODUCTVERSION {numeros}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "041604B0"
    BEGIN
      VALUE "CompanyName", "Brittico"
      VALUE "FileDescription", "League to Talk - aperta o falar do LoL por voce"
      VALUE "FileVersion", "{versao}"
      VALUE "InternalName", "league-to-talk"
      VALUE "OriginalFilename", "league-to-talk.exe"
      VALUE "ProductName", "League to Talk"
      VALUE "ProductVersion", "{versao}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x416, 1200
  END
END
"#,
        ico = ico.display().to_string().replace('\\', "/"),
        manifesto = manifesto.display().to_string().replace('\\', "/"),
    );
    std::fs::write(&rc, texto).unwrap();
    match Command::new("llvm-rc")
        .arg("/FO")
        .arg(&res)
        .arg(&rc)
        .status()
    {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg-bins={}", res.display()),
        _ => println!("cargo:warning=llvm-rc não rodou: o .exe fica sem ícone e sem versão"),
    }
}
