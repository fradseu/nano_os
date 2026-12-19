// Heap: a memória que se pede na hora, do tamanho que precisar, e se devolve em
// qualquer ordem. Este módulo junta as peças: pega páginas no `pmm`, dá a elas
// endereços seguidos com a `paginacao` e entrega tudo à `lista_livre`.
//
// O #[global_allocator] é a tomada em que o Rust liga o Box, o Vec e a String.

use core::alloc::{GlobalAlloc, Layout};
use core::fmt::Write;

use crate::lista_livre::ListaLivre;
use crate::paginacao::{self, ESCRITA, Erro, NAO_EXECUTA, TAMANHO_PAGINA};
use crate::pmm;
use crate::serial::Serial;
use crate::trava::Trava;

// Um endereço livre e fácil de reconhecer: 0x4444... na serial é o heap. As
// páginas vizinhas ficam sem mapear, então passar da borda dá #PF na hora.
pub const INICIO: u64 = 0x4444_4444_0000;
const PAGINAS: u64 = 25;
pub const TAMANHO: usize = (PAGINAS * TAMANHO_PAGINA) as usize; // 100 KiB

struct Heap(Trava<ListaLivre>);

#[global_allocator]
static HEAP: Heap = Heap(Trava::nova(ListaLivre::nova()));

// Seguro: a trava garante um pedido por vez, e a lista nunca entrega o mesmo
// pedaço a dois donos. Ponteiro nulo é o jeito combinado de dizer "não há".
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, pedido: Layout) -> *mut u8 {
        self.0.com(|lista| lista.alocar(pedido))
    }

    unsafe fn dealloc(&self, ponteiro: *mut u8, pedido: Layout) {
        self.0.com(|lista| unsafe { lista.devolver(ponteiro, pedido.size()) });
    }
}

// Antes do init a lista está vazia: um Box aqui falharia com aviso, sem estragar nada.
pub fn init() -> Result<(), Erro> {
    for pagina in 0..PAGINAS {
        let fis = pmm::alloc_pages(1).ok_or(Erro::SemMemoria)?;
        paginacao::mapear(INICIO + pagina * TAMANHO_PAGINA, fis, ESCRITA | NAO_EXECUTA)?;
    }
    // "Devolver" o heap inteiro é como ele começa: um único pedaço livre.
    HEAP.0.com(|lista| unsafe { lista.devolver(INICIO as *mut u8, TAMANHO) });
    let _ = writeln!(Serial, "heap: {} KiB em {INICIO:#x} ({PAGINAS} paginas)", TAMANHO / 1024);
    Ok(())
}

// Quantos pedaços livres e quantos bytes livres.
pub fn livres() -> (usize, usize) {
    HEAP.0.com(|lista| lista.livres())
}
