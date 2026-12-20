// Pilhas das tarefas: cada tarefa precisa da sua, porque é na pilha que ficam
// as variáveis locais e o caminho de volta de cada função.
//
// Embaixo de cada pilha fica uma página SEM mapear, a página de guarda. A pilha
// cresce para baixo: se passar do fim, bate na guarda e a CPU avisa na hora, em
// vez de estragar em silêncio a memória do vizinho.
//
//   | guarda | 16 KiB da tarefa 1 | guarda | 16 KiB da tarefa 2 | ...

use crate::paginacao::{self, ESCRITA, Erro, NAO_EXECUTA, TAMANHO_PAGINA};
use crate::pmm;

// Fácil de reconhecer na serial: 0x5555... é pilha de tarefa.
const INICIO: u64 = 0x5555_0000_0000;
const PAGINAS: u64 = 4;
const PASSO: u64 = (PAGINAS + 1) * TAMANHO_PAGINA;

// Cria a pilha de número `numero` e devolve o topo, por onde ela começa.
pub fn criar(numero: usize) -> Result<u64, Erro> {
    let guarda = INICIO + numero as u64 * PASSO;
    for pagina in 1..=PAGINAS {
        let fis = pmm::alloc_pages(1).ok_or(Erro::SemMemoria)?;
        paginacao::mapear(guarda + pagina * TAMANHO_PAGINA, fis, ESCRITA | NAO_EXECUTA)?;
    }
    Ok(topo(numero))
}

pub fn topo(numero: usize) -> u64 {
    INICIO + (numero as u64 + 1) * PASSO
}

// Se o endereço cair numa página de guarda, diz de qual pilha ela é.
pub fn dona_da_guarda(endereco: u64) -> Option<usize> {
    let distancia = endereco.checked_sub(INICIO)?;
    (distancia % PASSO < TAMANHO_PAGINA).then_some((distancia / PASSO) as usize)
}
