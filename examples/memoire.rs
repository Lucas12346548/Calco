//! Mémoire allouée par l'application : tas maximal pendant une longue utilisation, plus l'image de la fenêtre.
use calco_core::{canvas::{Canvas, Fonts}, engine::map_char, ui::*};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Count;
static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        PEAK.fetch_max(NOW.fetch_add(l.size(), Relaxed) + l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        NOW.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Count = Count;

fn main() {
    let fonts = Fonts::load();
    let mut ui = Ui::new();
    let s = 1.0;
    let mut buf = vec![0u32; (W * H * s * s) as usize];
    for i in 0..300 {
        for c in format!("{i}*12.5+√({i}+9)/7=").chars() {
            ui.act(if c == '=' { Act::Equals } else { Act::Ch(map_char(c).unwrap()) });
            ui.tick(0.016);
            ui.draw(&mut Canvas::new(&mut buf, (W * s) as i32, (H * s) as i32, s, &fonts));
        }
    }
    println!("image {} Ko, pic total {} Ko, en fin {} Ko", buf.len() * 4 / 1024, PEAK.load(Relaxed) / 1024, NOW.load(Relaxed) / 1024);
}
