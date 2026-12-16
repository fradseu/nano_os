// PIC 8259: o chip que junta os pedidos de interrupção do hardware (as IRQs:
// relógio, teclado, disco...) e avisa a CPU. No PC são dois em cascata:
// o mestre (IRQ 0..7) e o escravo (IRQ 8..15), pendurado na IRQ 2 do mestre.
//
// Problema de fábrica: por padrão o mestre entrega as IRQs 0..7 nos vetores
// 8..15, que no modo 64 bits são EXCEÇÕES da CPU (o 8 é o double fault!).
// Por isso o primeiro passo é "remapear": mandar as IRQs para 32..47, logo
// depois das 32 exceções.

use crate::porta::{esperar, inb, outb};
use crate::serial;

const MESTRE_CMD: u16 = 0x20;
const MESTRE_DADOS: u16 = 0x21;
const ESCRAVO_CMD: u16 = 0xA0;
const ESCRAVO_DADOS: u16 = 0xA1;

// IRQ n vira o vetor VETOR_BASE + n na IDT. A IDT importa daqui.
pub const VETOR_BASE: u8 = 32;

// Comando "fim de interrupção" (End Of Interrupt).
const EOI: u8 = 0x20;

pub fn init() {
    unsafe {
        // A sequência de inicialização tem 4 "palavras" (ICW1..ICW4), sempre
        // nesta ordem, para os dois chips.
        outb(MESTRE_CMD, 0x11); // ICW1: começar a configurar, haverá ICW4
        esperar();
        outb(ESCRAVO_CMD, 0x11);
        esperar();
        outb(MESTRE_DADOS, VETOR_BASE); // ICW2: IRQ 0..7  -> vetores 32..39
        esperar();
        outb(ESCRAVO_DADOS, VETOR_BASE + 8); // ICW2: IRQ 8..15 -> vetores 40..47
        esperar();
        outb(MESTRE_DADOS, 0b0000_0100); // ICW3: há um escravo na IRQ 2
        esperar();
        outb(ESCRAVO_DADOS, 2); // ICW3: o escravo sabe que é o número 2
        esperar();
        outb(MESTRE_DADOS, 0x01); // ICW4: modo 8086 (o normal no PC)
        esperar();
        outb(ESCRAVO_DADOS, 0x01);
        esperar();

        // Máscaras: bit 1 = IRQ bloqueada. Começa tudo bloqueado; cada driver
        // libera a sua linha no próprio init (veja liberar, abaixo).
        outb(MESTRE_DADOS, 0xFF);
        outb(ESCRAVO_DADOS, 0xFF);
    }

    serial::write_str("pic: IRQs remapeadas para os vetores 32..47 (todas bloqueadas)\n");
}

// Libera uma IRQ, mexendo só no bit dela: lê a máscara atual, zera o bit e
// grava de volta. Assim o PIC não precisa saber quais aparelhos existem;
// quem sabe é cada driver.
pub fn liberar(irq: u8) {
    let (porta, bit) = if irq < 8 { (MESTRE_DADOS, irq) } else { (ESCRAVO_DADOS, irq - 8) };
    unsafe {
        let mascara = inb(porta);
        outb(porta, mascara & !(1 << bit));
    }
    // As IRQs do escravo chegam pela linha 2 do mestre: ela precisa estar aberta.
    if irq >= 8 {
        liberar(2);
    }
}

// O PIC não manda a próxima interrupção enquanto não recebe o EOI da atual.
// Esquecer isto é o bug clássico do "relógio que bateu uma vez e parou".
pub fn fim_de_interrupcao(irq: u8) {
    unsafe {
        if irq >= 8 {
            outb(ESCRAVO_CMD, EOI);
        }
        outb(MESTRE_CMD, EOI);
    }
}
