//! Numéros de version, partagés entre la calculatrice et son programme de mise à jour.

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
/// Codes de sortie de Calco-maj.exe. Au delà de 1000, c'est un numéro de version.
pub const UP_TO_DATE: u32 = 0;
pub const FAILED: u32 = 1;
pub const OFFLINE: u32 = 2;

/// "1.7.0" devient 1007000.
pub fn number(v: &str) -> Option<u32> {
    let parts: Vec<&str> = v.split('.').collect();
    if parts.len() != 3 || parts.iter().any(|p| p.is_empty() || p.len() > 3 || !p.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    parts.iter().try_fold(0u32, |n, p| n.checked_mul(1000)?.checked_add(p.parse().ok()?))
}

pub fn label(n: u32) -> String {
    format!("{}.{}.{}", n / 1_000_000, n / 1000 % 1000, n % 1000)
}

pub fn is_newer(n: u32) -> bool {
    number(CURRENT).is_some_and(|c| n > c)
}

/// Fiche publiée avec chaque version : une ligne « nom=valeur ».
pub struct Sheet {
    pub version: String,
    pub size: usize,
    pub sha256: [u8; 32],
    /// Lignes des nouveautés, telles quelles : « note= » en français, « note.en= » en anglais.
    pub notes: Vec<String>,
}

pub fn read_sheet(text: &str) -> Option<Sheet> {
    let value = |name: &str| text.lines().find_map(|l| l.trim().strip_prefix(name)?.strip_prefix('='));
    let version = value("version")?;
    number(version)?;
    let size = value("size")?.parse().ok().filter(|n| (1..50_000_000).contains(n))?;
    let hex = value("sha256")?;
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut sha256 = [0; 32];
    for (i, b) in sha256.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    let notes = text.lines().map(str::trim).filter(|l| l.starts_with("note=") || l.starts_with("note.")).take(200).map(|n| n.chars().take(320).collect()).collect();
    Some(Sheet { version: version.into(), size, sha256, notes })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(number("1.7.0"), Some(1_007_000));
        assert!(number("1.10.0") > number("1.9.9"));
        for bad in ["1.7", "1.a.0", "1.2.3.4", "", "1..2", "-1.0.0"] {
            assert_eq!(number(bad), None, "{bad}");
        }
        assert_eq!(label(number("12.34.567").unwrap()), "12.34.567");
        assert!(number(CURRENT).is_some() && !is_newer(number(CURRENT).unwrap()));
    }

    #[test]
    fn fiche() {
        let h = "ab".repeat(32);
        let s = read_sheet(&format!("version=2.0.1\r\nsize=1234\r\nsha256={h}\r\nnote=1. Un thème.\r\nnote.en=A button.\r\n")).unwrap();
        assert_eq!((s.version.as_str(), s.size, s.sha256), ("2.0.1", 1234, [0xab; 32]));
        assert_eq!(s.notes, ["note=1. Un thème.", "note.en=A button."]);
        assert!(read_sheet(&format!("version=2.0.1\nsize=0\nsha256={h}")).is_none());
        assert!(read_sheet("version=2.0.1\nsize=12\nsha256=abcd").is_none());
        assert!(read_sheet("<html>").is_none());
    }
}
