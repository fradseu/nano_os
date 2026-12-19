#![no_std]
#![no_main]

extern crate alloc;

mod framebuffer;
mod gdt;
mod heap;
mod hhdm;
mod idt;
mod layout;
mod linha;
mod lista_livre;
mod memmap;
mod paginacao;
mod pic;
mod pmm;
mod porta;
mod relogio;
mod serial;
mod teclado;
mod trava;
mod tss;

use alloc::{boxed::Box, string::String, vec::Vec};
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

    paginacao::init();
    if let Err(erro) = testar_paginacao() {
        let _ = writeln!(serial::Serial, "paginacao: o teste falhou: {erro:?}");
    }

    // Sem heap, o primeiro Box derrubaria o kernel: melhor parar avisando.
    if let Err(erro) = heap::init() {
        let _ = writeln!(serial::Serial, "heap: nao consegui criar: {erro:?}, parando");
        parar();
    }
    testar_heap();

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

// Prova, a cada boot, que sabemos criar endereços: este é o mesmo endereço que
// derrubou o kernel com #PF na aula 2. Escreve por ele e lê pelo espelho
// (HHDM): se os dois virem o mesmo valor, são dois nomes da mesma página.
fn testar_paginacao() -> Result<(), paginacao::Erro> {
    use paginacao::{ESCRITA, Erro, NAO_EXECUTA};
    const VIRT: u64 = 0x7000_0000_0000;
    const VALOR: u64 = 0xCAFE;

    let fis = pmm::alloc_pages(1).ok_or(Erro::SemMemoria)?;
    let espelho: *mut u64 = hhdm::ponteiro(fis).ok_or(Erro::SemHhdm)?;

    paginacao::mapear(VIRT, fis, ESCRITA | NAO_EXECUTA)?;
    // Seguro: VIRT acabou de ser ligado a uma página que é só nossa.
    let lido = unsafe {
        (VIRT as *mut u64).write_volatile(VALOR);
        espelho.read_volatile()
    };
    paginacao::desmapear(VIRT)?;

    let _ = writeln!(
        serial::Serial,
        "paginacao: {VIRT:#x} -> {fis:#x}, escrevi {VALOR:#x}, o espelho leu {lido:#x}"
    );
    Ok(())
}

// Prova, a cada boot, que o heap entrega e recebe de volta: usa os três tipos
// que ele libera e confere que, no fim, tudo voltou a ser um pedaço livre só.
fn testar_heap() {
    let antes = heap::livres();
    {
        let numero = Box::new(42);
        let quadrados: Vec<u64> = (1..=10).map(|n| n * n).collect();
        let mut texto = String::from("nano");
        texto.push_str("_os");
        let _ = writeln!(
            serial::Serial,
            "heap: Box {numero}, Vec com soma {}, String \"{texto}\"",
            quadrados.iter().sum::<u64>()
        );
    } // Aqui os três saem de cena e o Rust devolve a memória sozinho.
    let depois = heap::livres();
    let _ = writeln!(
        serial::Serial,
        "heap: {} bytes livres em {} pedaco(s), {}",
        depois.1,
        depois.0,
        if antes == depois { "tudo devolvido" } else { "FALTOU devolver" }
    );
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
