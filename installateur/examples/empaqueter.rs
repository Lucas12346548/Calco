//! Compresse les programmes et les colle à la fin de l'installateur.
//! cargo run --release --example empaqueter -- installateur.exe sortie.exe Calco.exe Calco-maj.exe
use std::{fs, path::Path};

/// SHA-256 écrit ici pour ne pas ajouter de dépendance à un outil de compilation.
fn sha256(data: &[u8]) -> [u8; 32] {
    let primes: Vec<u64> = (2..312u64).filter(|n| (2..*n).all(|d| n % d != 0)).collect();
    // Partie décimale des racines cubiques et carrées des nombres premiers.
    let root = |p: u64, cube: bool| {
        let (mut lo, mut hi) = (0u128, 1u128 << 40);
        let goal = (p as u128) << if cube { 96 } else { 64 };
        while hi - lo > 1 {
            let m = (lo + hi) / 2;
            if (if cube { m * m * m } else { m * m }) <= goal { lo = m } else { hi = m }
        }
        lo as u32
    };
    let k: Vec<u32> = primes.iter().take(64).map(|p| root(*p, true)).collect();
    let mut h: Vec<u32> = primes.iter().take(8).map(|p| root(*p, false)).collect();
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&(data.len() as u64 * 8).to_be_bytes());
    for block in m.chunks_exact(64) {
        let mut w: Vec<u32> = block.chunks_exact(4).map(|b| u32::from_be_bytes(b.try_into().unwrap())).collect();
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ a >> 3;
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ b >> 10;
            w.push(w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1));
        }
        let mut v = h.clone();
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let t1 = v[7].wrapping_add(s1).wrapping_add(v[4] & v[5] ^ !v[4] & v[6]).wrapping_add(k[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let t2 = s0.wrapping_add(v[0] & v[1] ^ v[0] & v[2] ^ v[1] & v[2]);
            v.rotate_right(1);
            v[4] = v[4].wrapping_add(t1);
            v[0] = t1.wrapping_add(t2);
        }
        h.iter_mut().zip(&v).for_each(|(a, b)| *a = a.wrapping_add(*b));
    }
    let mut out = [0; 32];
    out.chunks_exact_mut(4).zip(h).for_each(|(o, v)| o.copy_from_slice(&v.to_be_bytes()));
    out
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let hex: String = sha256(b"abc").iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    let stub = fs::read(&a[0]).unwrap();
    let files: Vec<_> = a[2..]
        .iter()
        .map(|p| {
            let raw = fs::read(p).unwrap();
            let packed = zstd::encode_all(&raw[..], 22).unwrap();
            let name = Path::new(p).file_name().unwrap().to_str().unwrap().to_string();
            println!("{name} : {} octets, {} compressés", raw.len(), packed.len());
            (name, sha256(&raw), raw, packed)
        })
        .collect();
    let items: Vec<_> = files.iter().map(|(n, h, r, p)| (n.as_str(), &r[..], &p[..], *h)).collect();
    let out = pose::paquet::join(&stub, &items);
    // Relu et décompressé avant d'être écrit.
    let pack = pose::paquet::open(out.clone()).unwrap();
    for (i, f) in pack.items.iter().zip(&files) {
        assert_eq!(pack.unpack(i, &mut |_| true).unwrap(), f.2);
    }
    println!("{} : {} octets, dont {} pour l'installateur", a[1], out.len(), stub.len());
    fs::write(&a[1], out).unwrap();
}
