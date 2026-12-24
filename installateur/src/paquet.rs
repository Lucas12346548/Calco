//! Paquet collé à la fin de l'installateur : les programmes compressés avec zstd, une table et une signature.
//! Sans paquet, le même programme sert de désinstallateur.
use std::io::Read;

const MAGIC: &[u8; 8] = b"CALCOPK1";

#[derive(Debug, PartialEq)]
pub struct Item {
    pub name: String,
    pub size: usize,
    pub sha256: [u8; 32],
    start: usize,
    end: usize,
}

pub struct Pack {
    file: Vec<u8>,
    pub items: Vec<Item>,
    /// Taille du programme seul.
    pub stub: usize,
}

/// Table : version, puis « nom taille compressée sha256 » par ligne.
pub fn join(stub: &[u8], items: &[(&str, &[u8], &[u8], [u8; 32])]) -> Vec<u8> {
    let mut out = stub.to_vec();
    let mut table = String::new();
    for (name, raw, packed, sha) in items {
        out.extend_from_slice(packed);
        let hex: String = sha.iter().map(|b| format!("{b:02x}")).collect();
        table += &format!("{name} {} {} {hex}\n", raw.len(), packed.len());
    }
    out.extend_from_slice(table.as_bytes());
    out.extend_from_slice(&(table.len() as u32).to_le_bytes());
    out.extend_from_slice(MAGIC);
    out
}

/// None si le fichier n'a pas de paquet, ou s'il est coupé.
pub fn open(file: Vec<u8>) -> Option<Pack> {
    let end = file.len().checked_sub(12)?;
    if &file[end + 4..] != MAGIC {
        return None;
    }
    let len = u32::from_le_bytes(file[end..end + 4].try_into().ok()?) as usize;
    let table = end.checked_sub(len)?;
    let mut items = Vec::new();
    for line in std::str::from_utf8(&file[table..end]).ok()?.lines() {
        let f: Vec<&str> = line.split(' ').collect();
        let [name, size, packed, hex] = f[..] else { return None };
        // Un nom de fichier simple, jamais un chemin.
        if hex.len() != 64 || !hex.is_ascii() || name.is_empty() || name.contains(['\\', '/', ':']) {
            return None;
        }
        let mut sha256 = [0; 32];
        for (i, b) in sha256.iter_mut().enumerate() {
            *b = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
        }
        items.push(Item { name: name.into(), size: size.parse().ok()?, sha256, start: packed.parse().ok()?, end: 0 });
    }
    let mut end = table;
    for i in items.iter_mut().rev() {
        let start = end.checked_sub(i.start)?;
        (i.start, i.end, end) = (start, end, start);
    }
    Some(Pack { file, items, stub: end })
}

impl Pack {
    pub fn stub(&self) -> &[u8] {
        &self.file[..self.stub]
    }
    /// Décompresse un programme. `step` reçoit le nombre d'octets ajoutés et peut tout arrêter.
    pub fn unpack(&self, i: &Item, step: &mut dyn FnMut(usize) -> bool) -> Option<Vec<u8>> {
        let mut z = ruzstd::decoding::StreamingDecoder::new(&self.file[i.start..i.end]).ok()?;
        let mut out = Vec::with_capacity(i.size);
        let mut part = [0u8; 16384];
        loop {
            let n = z.read(&mut part).ok()?;
            if n == 0 {
                break;
            }
            out.extend_from_slice(&part[..n]);
            if out.len() > i.size || !step(n) {
                return None;
            }
        }
        (out.len() == i.size).then_some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aller_retour() {
        let a: Vec<u8> = (0..200_000u32).map(|i| (i * i >> 7) as u8).collect();
        let b = b"petit".to_vec();
        let z = |d: &[u8]| zstd::encode_all(d, 19).unwrap();
        let (za, zb) = (z(&a), z(&b));
        let file = join(b"MZ programme", &[("Calco.exe", &a, &za, [7; 32]), ("b.exe", &b, &zb, [9; 32])]);
        let p = open(file.clone()).unwrap();
        assert_eq!((p.stub(), p.items.len(), p.items[1].sha256), (&b"MZ programme"[..], 2, [9; 32]));
        assert_eq!(p.unpack(&p.items[0], &mut |_| true).unwrap(), a);
        assert_eq!(p.unpack(&p.items[1], &mut |_| true).unwrap(), b);
        assert!(p.unpack(&p.items[0], &mut |_| false).is_none());
        assert!(open(b"MZ programme".to_vec()).is_none());
        assert!(open(file[..file.len() - 1].to_vec()).is_none());
        assert!(open(join(b"MZ", &[("..\\x", &b, &zb, [0; 32])])).is_none());
    }
}
