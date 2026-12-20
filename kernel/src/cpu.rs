// As poucas ordens que só a CPU cumpre: dormir, ligar e desligar interrupções.
// Ficam aqui para o resto do kernel falar por nomes, e não por assembly.

use core::arch::asm;

// Bit 9 do RFLAGS: 1 = a CPU está aceitando interrupções.
const INTERRUPCOES_LIGADAS: u64 = 1 << 9;

// Dorme até a próxima interrupção, em vez de gastar ciclos num laço vazio.
pub fn dormir() {
    unsafe { asm!("hlt", options(nomem, nostack)) };
}

// Para de vez: nem o relógio acorda mais ninguém.
pub fn parar() -> ! {
    loop {
        unsafe { asm!("cli", "hlt", options(nomem, nostack)) };
    }
}

pub fn interrupcoes_ligadas() -> bool {
    let rflags: u64;
    unsafe { asm!("pushfq", "pop {}", out(reg) rflags) };
    rflags & INTERRUPCOES_LIGADAS != 0
}

pub fn ligar_interrupcoes() {
    // Sem "nomem": o compilador não pode empurrar escritas para depois daqui.
    unsafe { asm!("sti", options(nostack)) };
}

// Desliga e conta como estava antes, para ninguém religar cedo demais.
pub fn desligar_interrupcoes() -> bool {
    let ligadas = interrupcoes_ligadas();
    unsafe { asm!("cli", options(nostack)) };
    ligadas
}

// Roda um trecho que nenhuma interrupção pode cortar no meio.
pub fn sem_interrupcoes<R>(fazer: impl FnOnce() -> R) -> R {
    let ligadas = desligar_interrupcoes();
    let resposta = fazer();
    if ligadas {
        ligar_interrupcoes();
    }
    resposta
}
