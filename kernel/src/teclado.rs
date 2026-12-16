// Driver do teclado PS/2. O controlador de teclado (chip 8042) recebe cada
// tecla apertada ou solta e:
// 1. põe um byte, o "scancode", na porta 0x60;
// 2. puxa a IRQ 1 do PIC.
//
// Este módulo só cuida dos BYTES: ler a porta e guardar numa fila. Traduzir
// byte em letra é trabalho do layout.rs; montar a linha digitada, do linha.rs.

use core::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

use crate::pic;
use crate::porta::inb;
use crate::serial;

const PORTA_DADOS: u16 = 0x60;
const PORTA_STATUS: u16 = 0x64;

// Fila circular: o tratador da interrupção põe bytes, o main tira. Cabe uma
// rajada de 64 bytes (32 teclas, contando apertar e soltar) antes de o main
// precisar ler.
const TAMANHO: usize = 64;

// Um produtor (o tratador) e um consumidor (o main), cada um mexendo só no
// seu contador. Os contadores só crescem (wrapping_add, de propósito) e a
// posição no vetor é o resto da divisão por TAMANHO.
struct Fila {
    bytes: [AtomicU8; TAMANHO],
    escrita: AtomicUsize,
    leitura: AtomicUsize,
}

impl Fila {
    // Devolve false se a fila estiver cheia: o byte é perdido, mas o
    // tratador nunca fica esperando.
    fn colocar(&self, byte: u8) -> bool {
        let escrita = self.escrita.load(Ordering::Relaxed);
        let leitura = self.leitura.load(Ordering::Acquire);
        if escrita.wrapping_sub(leitura) == TAMANHO {
            return false;
        }
        self.bytes[escrita % TAMANHO].store(byte, Ordering::Relaxed);
        // Release: o byte acima fica visível antes do contador novo.
        self.escrita.store(escrita.wrapping_add(1), Ordering::Release);
        true
    }

    fn tirar(&self) -> Option<u8> {
        let leitura = self.leitura.load(Ordering::Relaxed);
        let escrita = self.escrita.load(Ordering::Acquire);
        if leitura == escrita {
            return None;
        }
        let byte = self.bytes[leitura % TAMANHO].load(Ordering::Relaxed);
        self.leitura.store(leitura.wrapping_add(1), Ordering::Release);
        Some(byte)
    }
}

static FILA: Fila = Fila {
    bytes: [const { AtomicU8::new(0) }; TAMANHO],
    escrita: AtomicUsize::new(0),
    leitura: AtomicUsize::new(0),
};

pub fn init() {
    unsafe {
        // Joga fora bytes que sobraram do boot (bit 0 do status = "tem byte
        // esperando na 0x60"). Sem isso, a primeira IRQ traria lixo antigo.
        while inb(PORTA_STATUS) & 1 != 0 {
            inb(PORTA_DADOS);
        }
    }
    pic::liberar(1);
    serial::write_str("teclado: pronto (IRQ 1), digite algo e aperte Enter\n");
}

// Chamado pelo tratador da IRQ 1, com as interrupções desligadas: lê o byte
// (o que também avisa o controlador "pode mandar o próximo") e guarda.
pub fn ao_receber_irq() {
    let scancode = unsafe { inb(PORTA_DADOS) };
    FILA.colocar(scancode);
}

// Chamado pelo main, fora da interrupção.
pub fn ler_scancode() -> Option<u8> {
    FILA.tirar()
}
