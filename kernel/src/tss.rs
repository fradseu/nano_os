// TSS (Task State Segment): no x86_64 ela não guarda mais "tarefas", como o
// nome sugere. Sobrou só uma lista de pilhas que a CPU troca sozinha:
// - rsp[0..2]: a pilha do kernel quando um programa do anel 3 é interrompido
//   (ainda não temos programas de usuário; fica para depois);
// - ist[0..6]: a IST (Interrupt Stack Table), sete pilhas de emergência. Uma
//   entrada da IDT pode pedir "use a pilha IST n", e a CPU troca de pilha
//   ANTES de empilhar qualquer coisa. É isso que salva o double fault quando
//   a pilha normal está quebrada.

use core::fmt::Write;
use core::mem::size_of;

use crate::serial::Serial;

// A CPU numera as pilhas de 1 a 7 (0 na IDT quer dizer "não troque").
// Esta constante é a única fonte da verdade: a IDT importa daqui.
pub const IST_DOUBLE_FAULT: u8 = 1;

// 20 KiB: folgado para o tratador formatar texto e escrever na serial.
const TAMANHO_PILHA: usize = 4096 * 5;

// Formato exigido pela Intel, byte a byte, sem espaços entre os campos.
#[repr(C, packed)]
pub struct Tss {
    reservado0: u32,
    rsp: [u64; 3],
    reservado1: u64,
    ist: [u64; 7],
    reservado2: u64,
    reservado3: u16,
    // Onde começaria o mapa de portas de I/O. Apontar para o fim da TSS
    // significa "não há mapa".
    iomap_base: u16,
}

// Se alguém mexer na struct e errar um campo, o build quebra aqui, em vez de
// a CPU ler lixo em tempo de execução.
const _: () = assert!(size_of::<Tss>() == 104);

#[repr(C, align(16))]
struct Pilha([u8; TAMANHO_PILHA]);

static mut PILHA_DOUBLE_FAULT: Pilha = Pilha([0; TAMANHO_PILHA]);

static mut TSS: Tss = Tss {
    reservado0: 0,
    rsp: [0; 3],
    reservado1: 0,
    ist: [0; 7],
    reservado2: 0,
    reservado3: 0,
    iomap_base: size_of::<Tss>() as u16,
};

// Preenche a IST e devolve o endereço da TSS, que a GDT precisa para montar
// o descritor. Quem chama é só o gdt::init: assim ninguém consegue carregar a
// GDT com uma TSS ainda vazia.
pub fn init() -> u64 {
    unsafe {
        let base = &raw const PILHA_DOUBLE_FAULT as u64;
        // A pilha cresce para baixo: a CPU começa a empilhar pelo topo.
        let topo = base + TAMANHO_PILHA as u64;

        let mut ist = [0u64; 7];
        ist[(IST_DOUBLE_FAULT - 1) as usize] = topo;

        // Escreve a TSS inteira de uma vez pelo ponteiro: não dá para criar
        // &mut num campo de struct packed (poderia estar desalinhado).
        let tss = &raw mut TSS;
        tss.write(Tss {
            reservado0: 0,
            rsp: [0; 3],
            reservado1: 0,
            ist,
            reservado2: 0,
            reservado3: 0,
            iomap_base: size_of::<Tss>() as u16,
        });

        let _ = writeln!(
            Serial,
            "tss: pilha de emergencia IST{IST_DOUBLE_FAULT} de {base:#x} a {topo:#x} ({} KiB)",
            TAMANHO_PILHA / 1024
        );

        tss as u64
    }
}
