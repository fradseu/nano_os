// Escalonador: decide QUEM roda agora. Só decide; trocar de verdade é trabalho
// do `tarefa.rs`. Não conhece pilha, registrador nem relógio, e por isso pode
// ser testado fora do kernel.
//
// A regra é o rodízio ("round robin"): cada tarefa pronta tem a sua vez, em
// ordem, e depois da última volta à primeira.

use alloc::vec::Vec;

// A tarefa 0 é a ociosa: só dorme. Roda apenas quando não há mais ninguém.
pub const OCIOSA: usize = 0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Estado {
    Pronta,
    Dormindo(u64), // até qual tique do relógio
    Terminada,
}

pub struct Escalonador {
    estados: Vec<Estado>,
    atual: usize,
}

impl Escalonador {
    pub const fn novo() -> Self {
        Self { estados: Vec::new(), atual: OCIOSA }
    }

    pub fn atual(&self) -> usize {
        self.atual
    }

    pub fn estado(&self, numero: usize) -> Estado {
        self.estados[numero]
    }

    // O lugar de uma tarefa terminada pode ser usado de novo.
    pub fn vaga(&self) -> Option<usize> {
        self.estados.iter().position(|estado| *estado == Estado::Terminada)
    }

    // Põe a tarefa na roda. O número é o da vaga ou o próximo da fila.
    pub fn entrar(&mut self, numero: usize) {
        if numero == self.estados.len() {
            self.estados.push(Estado::Pronta);
        } else {
            self.estados[numero] = Estado::Pronta;
        }
    }

    // Só a própria tarefa decide dormir ou terminar.
    pub fn mudar_atual(&mut self, estado: Estado) {
        self.estados[self.atual] = estado;
    }

    // Acorda quem já dormiu o bastante e passa a vez à próxima da roda.
    pub fn proxima(&mut self, agora: u64) -> usize {
        for estado in &mut self.estados {
            if matches!(*estado, Estado::Dormindo(ate) if ate <= agora) {
                *estado = Estado::Pronta;
            }
        }
        let quantas = self.estados.len();
        self.atual = (1..=quantas)
            .map(|passo| (self.atual + passo) % quantas)
            .find(|numero| *numero != OCIOSA && self.estados[*numero] == Estado::Pronta)
            .unwrap_or(OCIOSA);
        self.atual
    }
}
