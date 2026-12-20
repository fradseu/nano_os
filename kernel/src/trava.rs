// Trava: deixa um pedaço de código por vez mexer num dado compartilhado.
//
// São três jeitos de pedir, conforme quem pede pode ou não esperar:
// - com:     trabalho curto. Desliga as interrupções: ninguém corta no meio.
// - esperar: trabalho longo, entre tarefas. Passa a vez até o dado ficar livre.
// - tentar:  quem não pode esperar. Ocupado? Desiste na hora.
//
// Isto vale para um processador só. Com vários, o `com` também teria de esperar
// o outro processador terminar (um spinlock).

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::cpu;

pub struct Trava<T> {
    ocupada: AtomicBool,
    dado: UnsafeCell<T>,
}

// Seguro: o dado só sai daqui emprestado, para um usuário por vez.
unsafe impl<T: Send> Sync for Trava<T> {}

impl<T> Trava<T> {
    pub const fn nova(dado: T) -> Self {
        Self { ocupada: AtomicBool::new(false), dado: UnsafeCell::new(dado) }
    }

    // Empresta o dado só enquanto `usar` roda. Não há como esquecer de destravar.
    pub fn com<R>(&self, usar: impl FnOnce(&mut T) -> R) -> R {
        cpu::sem_interrupcoes(|| {
            // Se já estava ocupada, seguir em frente corromperia o dado em silêncio.
            self.tentar(usar).expect("trava: pega duas vezes")
        })
    }

    // Não desliga as interrupções, então o relógio não para. Enquanto o dado
    // estiver ocupado, chama `passar_a_vez`, para o dono poder terminar.
    //
    // Com as interrupções desligadas (num tratador ou num panic) esperar seria
    // para sempre: o dono nunca voltaria a rodar. Aí devolve None.
    pub fn esperar<R>(&self, passar_a_vez: fn(), usar: impl FnOnce(&mut T) -> R) -> Option<R> {
        while !self.pegar() {
            if !cpu::interrupcoes_ligadas() {
                return None;
            }
            passar_a_vez();
        }
        Some(self.usar_e_soltar(usar))
    }

    pub fn tentar<R>(&self, usar: impl FnOnce(&mut T) -> R) -> Option<R> {
        self.pegar().then(|| self.usar_e_soltar(usar))
    }

    // O swap olha e marca numa instrução só: não há um instante no meio em que
    // duas tarefas vejam a trava livre. Devolve true para quem conseguiu.
    fn pegar(&self) -> bool {
        !self.ocupada.swap(true, Ordering::Acquire)
    }

    // Só para quem acabou de pegar.
    fn usar_e_soltar<R>(&self, usar: impl FnOnce(&mut T) -> R) -> R {
        let resposta = usar(unsafe { &mut *self.dado.get() });
        self.ocupada.store(false, Ordering::Release);
        resposta
    }
}
