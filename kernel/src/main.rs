#![no_std]
#![no_main]

mod framebuffer;
mod gdt;
mod idt;
mod memmap;
mod pic;
mod pmm;
mod porta;
mod relogio;
mod serial;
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
    idt::ligar_interrupcoes();

    // O kernel agora tem "batimento": a cada tique o hlt acorda, e uma vez por
    // segundo mostramos quanto tempo passou desde que o relógio ligou.
    let mut proximo_segundo = relogio::TIQUES_POR_SEGUNDO;
    loop {
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack));
        }
        let tiques = relogio::tiques();
        if tiques >= proximo_segundo {
            let _ = writeln!(
                serial::Serial,
                "relogio: {} s ({tiques} tiques)",
                tiques / relogio::TIQUES_POR_SEGUNDO
            );
            proximo_segundo += relogio::TIQUES_POR_SEGUNDO;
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
