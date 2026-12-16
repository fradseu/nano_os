#![no_std]
#![no_main]

mod framebuffer;
mod gdt;
mod idt;
mod layout;
mod linha;
mod memmap;
mod pic;
mod pmm;
mod porta;
mod relogio;
mod serial;
mod teclado;
mod tss;

use core::fmt::Write;
use core::panic::PanicInfo;
use limine::BaseRevision;

#[used]
#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    serial::init();
    serial::write_str("nano_os: kernel iniciado\n");

    // O Limine marca aqui se entendeu a revisao do protocolo que pedimos.
    // Se nao entendeu, as respostas dele (mapa de memoria, framebuffer) nao
    // sao confiaveis: melhor parar avisando do que seguir com dados errados.
    if !BASE_REVISION.is_supported() {
        serial::write_str("nano_os: o Limine nao suporta a revisao pedida, parando\n");
        parar();
    }

    memmap::print_memory_map();
    pmm::init();
    gdt::init();
    idt::init();

    framebuffer::draw_rect(80, 60, 240, 120, 0x003B82F6);

    if let Some(p1) = pmm::alloc_pages(1) {
        serial::write_str("pmm: pagina 1 = ");
        serial::write_u64_hex(p1);
        serial::write_str("\n");
    }

    // Interrupções de hardware: primeiro tudo no lugar (PIC remapeado, relógio
    // programado, IDT com tratador), só então o sti abre a porta.
    pic::init();
    relogio::init();
    teclado::init();
    idt::ligar_interrupcoes();

    // O laço principal: dorme até a próxima interrupção (relógio ou teclado)
    // e, ao acordar, esvazia a fila do teclado. Cada peça faz uma coisa:
    // teclado = bytes, layout = byte vira letra, linha = letras viram linha.
    let mut interpretador = layout::Interpretador::novo();
    let mut linha = linha::Linha::nova();
    loop {
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack));
        }
        while let Some(scancode) = teclado::ler_scancode() {
            let Some(caractere) = interpretador.processar(scancode) else {
                continue;
            };
            if let Some(texto) = linha.receber(caractere) {
                let tiques = relogio::tiques();
                let _ = writeln!(
                    serial::Serial,
                    "[{}.{:02} s] voce digitou: {texto}",
                    tiques / relogio::TIQUES_POR_SEGUNDO,
                    tiques % relogio::TIQUES_POR_SEGUNDO
                );
            }
        }
    }
}

// Dorme a CPU para sempre: hlt espera a proxima interrupcao em vez de gastar
// ciclos num loop vazio.
fn parar() -> ! {
    loop {
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack));
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // O PanicInfo ja sabe se formatar: "panicked at arquivo:linha:coluna:"
    // seguido da mensagem. Assim o panic diz ONDE e POR QUE aconteceu.
    let _ = writeln!(serial::Serial, "nano_os: PANIC! {info}");
    parar();
}
