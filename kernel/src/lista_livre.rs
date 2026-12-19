// Lista livre: decide QUAL pedaço do heap entregar a cada pedido.
//
// O truque: a ficha que descreve um pedaço livre é escrita dentro do próprio
// pedaço. Ele está livre, ninguém usa aquele espaço. A lista não gasta nenhuma
// memória a mais, e cresce ou encolhe sozinha.
//
// A lista fica em ordem de endereço. Assim, na devolução, é fácil ver se o
// vizinho também está livre e juntar os dois num pedaço maior.

use core::alloc::Layout;
use core::ptr::null_mut;

struct Bloco {
    tamanho: usize,
    proximo: *mut Bloco,
}

// Tudo é múltiplo de 16 bytes, o tamanho da ficha. Então qualquer sobra, por
// menor que seja, sempre tem espaço para guardar a própria ficha.
const GRAO: usize = 16;
const _: () = assert!(size_of::<Bloco>() == GRAO);

pub struct ListaLivre {
    primeiro: *mut Bloco,
}

// Seguro: os blocos pertencem só à lista, não a quem a criou.
unsafe impl Send for ListaLivre {}

fn arredondar(tamanho: usize) -> Option<usize> {
    tamanho.max(1).checked_next_multiple_of(GRAO)
}

impl ListaLivre {
    pub const fn nova() -> Self {
        Self { primeiro: null_mut() }
    }

    // Entrega o primeiro pedaço em que o pedido cabe ("first fit"). Nulo = não há.
    pub fn alocar(&mut self, pedido: Layout) -> *mut u8 {
        let Some(tamanho) = arredondar(pedido.size()) else {
            return null_mut();
        };
        // `elo` aponta para quem aponta para o bloco atual: a cabeça da lista ou
        // o campo `proximo` do anterior. Assim, tirar da lista é um caso só.
        let mut elo: *mut *mut Bloco = &raw mut self.primeiro;
        // Seguro: todo bloco da lista foi escrito por nós dentro de memória livre.
        unsafe {
            while !(*elo).is_null() {
                let bloco = *elo;
                let proximo = (*bloco).proximo;
                let inicio = bloco as usize;
                let fim = inicio + (*bloco).tamanho;
                let entregue = inicio.next_multiple_of(pedido.align().max(GRAO));

                match entregue.checked_add(tamanho) {
                    Some(depois) if depois <= fim => {
                        // O que sobrar no fim vira um bloco livre novo.
                        let resto = if depois < fim {
                            let sobra = depois as *mut Bloco;
                            sobra.write(Bloco { tamanho: fim - depois, proximo });
                            sobra
                        } else {
                            proximo
                        };
                        // O que sobrar no começo (por alinhamento) continua livre.
                        if entregue > inicio {
                            bloco.write(Bloco { tamanho: entregue - inicio, proximo: resto });
                        } else {
                            *elo = resto;
                        }
                        return entregue as *mut u8;
                    }
                    _ => elo = &raw mut (*bloco).proximo,
                }
            }
        }
        null_mut()
    }

    // Recebe um pedaço de volta e junta com os vizinhos livres.
    //
    // # Safety
    // `ponteiro` e `tamanho` têm que ser os de uma entrega desta lista (ou uma
    // região nova, só dela), e ninguém pode continuar usando o pedaço.
    pub unsafe fn devolver(&mut self, ponteiro: *mut u8, tamanho: usize) {
        let tamanho = arredondar(tamanho).expect("lista: tamanho impossivel");
        let inicio = ponteiro as usize;
        let fim = inicio + tamanho;

        unsafe {
            // Acha os vizinhos: o último livre antes e o primeiro livre depois.
            let mut antes: *mut Bloco = null_mut();
            let mut depois = self.primeiro;
            while !depois.is_null() && (depois as usize) < inicio {
                antes = depois;
                depois = (*depois).proximo;
            }
            let fim_de_antes = if antes.is_null() { 0 } else { antes as usize + (*antes).tamanho };
            // Pedaço que já está livre não pode ser devolvido outra vez.
            assert!(
                fim_de_antes <= inicio && (depois.is_null() || fim <= depois as usize),
                "lista: pedaco devolvido duas vezes"
            );

            let mut novo = Bloco { tamanho, proximo: depois };
            if fim == depois as usize {
                novo.tamanho += (*depois).tamanho;
                novo.proximo = (*depois).proximo;
            }
            if antes.is_null() {
                self.primeiro = inicio as *mut Bloco;
                self.primeiro.write(novo);
            } else if fim_de_antes == inicio {
                (*antes).tamanho += novo.tamanho;
                (*antes).proximo = novo.proximo;
            } else {
                (*antes).proximo = inicio as *mut Bloco;
                (*antes).proximo.write(novo);
            }
        }
    }

    // Diagnóstico: quantos pedaços livres existem e quantos bytes eles somam.
    pub fn livres(&self) -> (usize, usize) {
        let (mut pedacos, mut bytes) = (0, 0);
        let mut bloco = self.primeiro;
        while !bloco.is_null() {
            unsafe {
                pedacos += 1;
                bytes += (*bloco).tamanho;
                bloco = (*bloco).proximo;
            }
        }
        (pedacos, bytes)
    }
}
