// O relógio do kernel. Usa o PIT (Programmable Interval Timer, chip 8253/8254),
// um contador que existe no PC desde 1981: ele conta numa frequência fixa de
// 1.193.182 Hz e, a cada N contagens, dispara a IRQ 0.
//
// Programamos N para dar 100 interrupções por segundo. Cada uma é um "tique".

use core::fmt::Write;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::pic;
use crate::porta::outb;
use crate::serial::Serial;

pub const TIQUES_POR_SEGUNDO: u64 = 100;

const FREQUENCIA_PIT: u64 = 1_193_182;
const PIT_CANAL0: u16 = 0x40;
const PIT_COMANDO: u16 = 0x43;

// Contador de tiques. Atômico, e não static mut, porque é escrito pelo
// tratador da interrupção e lido pelo código normal: o tipo garante que cada
// leitura e escrita acontece inteira, de uma vez só.
static TIQUES: AtomicU64 = AtomicU64::new(0);

pub fn init() {
    let divisor = FREQUENCIA_PIT / TIQUES_POR_SEGUNDO; // 11.931
    unsafe {
        // 0x36 = 00 11 011 0: canal 0, byte baixo e depois o alto,
        // modo 3 (onda quadrada), contagem binária.
        outb(PIT_COMANDO, 0x36);
        outb(PIT_CANAL0, divisor as u8);
        outb(PIT_CANAL0, (divisor >> 8) as u8);
    }
    pic::liberar(0);

    let _ = writeln!(
        Serial,
        "relogio: PIT a {TIQUES_POR_SEGUNDO} Hz (divisor {divisor})"
    );
}

// Chamado pelo tratador da IRQ 0. Faz o mínimo possível: o tratador roda com
// as interrupções desligadas, então quanto mais rápido, melhor.
pub fn tique() {
    TIQUES.fetch_add(1, Ordering::Relaxed);
}

pub fn tiques() -> u64 {
    TIQUES.load(Ordering::Relaxed)
}
