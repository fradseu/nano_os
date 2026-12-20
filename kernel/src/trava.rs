// Trava: deixa um pedaço de código por vez mexer num dado compartilhado.
//
// Com um processador só, quem pode atropelar o kernel no meio de uma conta é a
// interrupção. Por isso a trava desliga as interrupções enquanto o dado está em
// uso e depois devolve como estava. Com vários processadores isso não bastaria:
// seria preciso também esperar o outro terminar (um spinlock).

use core::arch::asm;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

// Bit 9 do RFLAGS: 1 = a CPU está aceitando interrupções.
const INTERRUPCOES_LIGADAS: u64 = 1 << 9;

pub struct Trava<T> {
    ocupada: AtomicBool,
    dado: UnsafeCell<T>,
}

// Seguro: o dado só sai daqui pelo `com`, que garante um usuário por vez.
unsafe impl<T: Send> Sync for Trava<T> {}

impl<T> Trava<T> {
    pub const fn nova(dado: T) -> Self {
        Self { ocupada: AtomicBool::new(false), dado: UnsafeCell::new(dado) }
    }

    // Empresta o dado só enquanto `usar` roda. Não há como esquecer de destravar.
    pub fn com<R>(&self, usar: impl FnOnce(&mut T) -> R) -> R {
        let ligadas = desligar_interrupcoes();
        // Se já estava ocupada, seguir em frente corromperia o dado em silêncio.
        assert!(!self.ocupada.swap(true, Ordering::Acquire), "trava: pega duas vezes");
        let resposta = usar(unsafe { &mut *self.dado.get() });
        self.ocupada.store(false, Ordering::Release);
        if ligadas {
            unsafe { asm!("sti", options(nomem, nostack)) };
        }
        resposta
    }

    // Para quem pode desistir: se o dado estiver ocupado, devolve None na hora.
    // Não desliga as interrupções: se uma delas tentar no meio, ela é que
    // desiste. Serve para trabalho demorado, que não pode parar o relógio.
    pub fn tentar<R>(&self, usar: impl FnOnce(&mut T) -> R) -> Option<R> {
        if self.ocupada.swap(true, Ordering::Acquire) {
            return None;
        }
        let resposta = usar(unsafe { &mut *self.dado.get() });
        self.ocupada.store(false, Ordering::Release);
        Some(resposta)
    }
}

// Desliga e conta como estava antes, para ninguém religar cedo demais.
fn desligar_interrupcoes() -> bool {
    let rflags: u64;
    unsafe { asm!("pushfq", "pop {}", "cli", out(reg) rflags) };
    rflags & INTERRUPCOES_LIGADAS != 0
}
