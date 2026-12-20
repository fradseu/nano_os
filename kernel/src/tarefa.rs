// Tarefas: vários trabalhos dividindo a mesma CPU.
//
// Uma tarefa parada é só uma pilha. Nela estão os registradores, as variáveis e
// o caminho de volta. Trocar de tarefa é guardar os registradores na pilha de
// quem sai e trocar o RSP pelo da pilha de quem entra.
//
// Há dois jeitos de sair: por vontade própria (`ceder`, `dormir`, terminar) ou
// porque o relógio bateu (`ao_tique`). Os dois usam a mesma troca.

use alloc::vec::Vec;

use crate::escalonador::{Escalonador, Estado, OCIOSA};
use crate::paginacao::Erro;
use crate::trava::Trava;
use crate::{cpu, pilha, relogio};

struct Ficha {
    nome: &'static str,
    entrada: fn(),
    rsp: u64, // onde a pilha parou; só vale enquanto a tarefa está fora da CPU
    tiques: u64,
}

struct Tarefas {
    fichas: Vec<Ficha>,
    escala: Escalonador,
}

static TAREFAS: Trava<Tarefas> =
    Trava::nova(Tarefas { fichas: Vec::new(), escala: Escalonador::novo() });

// O que se mostra de uma tarefa para quem está de fora.
pub struct Resumo {
    pub numero: usize,
    pub nome: &'static str,
    pub estado: Estado,
    pub tiques: u64,
}

// Quem chama vira a tarefa 0, a ociosa, e continua na pilha que já usava.
pub fn init() {
    TAREFAS.com(|t| {
        t.fichas.push(Ficha { nome: "ociosa", entrada: || {}, rsp: 0, tiques: 0 });
        t.escala.entrar(OCIOSA);
    });
}

pub fn criar(nome: &'static str, entrada: fn()) -> Result<usize, Erro> {
    TAREFAS.com(|t| {
        // O `pmm` não aceita páginas de volta: a pilha de quem terminou fica
        // para a próxima tarefa.
        let numero = match t.escala.vaga() {
            Some(vaga) => vaga,
            None => {
                let numero = t.fichas.len();
                pilha::criar(numero)?;
                t.fichas.push(Ficha { nome, entrada, rsp: 0, tiques: 0 });
                numero
            }
        };
        let rsp = preparar(pilha::topo(numero));
        t.fichas[numero] = Ficha { nome, entrada, rsp, tiques: 0 };
        t.escala.entrar(numero);
        Ok(numero)
    })
}

// Deixa a pilha nova igual à de uma tarefa que já tinha saído da CPU. Assim a
// primeira vez não é um caso especial: o `trocar` "volta" para o `comecar`.
fn preparar(topo: u64) -> u64 {
    let inicial: [u64; 8] = [
        0, 0, 0, 0, 0, 0,                  // r15, r14, r13, r12, rbx, rbp
        comecar as extern "C" fn() -> ! as usize as u64, // para onde o ret vai
        0, // o `comecar` nunca retorna; este 0 alinha a pilha como num call
    ];
    let rsp = topo - size_of_val(&inicial) as u64;
    // Seguro: a pilha acabou de ser mapeada (ou a dona dela terminou).
    unsafe { (rsp as *mut [u64; 8]).write(inicial) };
    rsp
}

// O primeiro código de toda tarefa.
extern "C" fn comecar() -> ! {
    let entrada = TAREFAS.com(|t| t.fichas[t.escala.atual()].entrada);
    // A troca chega aqui sempre com as interrupções desligadas.
    cpu::ligar_interrupcoes();
    entrada();
    sair_da_cpu(Estado::Terminada);
    unreachable!("tarefa terminada voltou a rodar");
}

// "Pode ir, eu espero a próxima vez."
pub fn ceder() {
    sair_da_cpu(Estado::Pronta);
}

pub fn dormir(tiques: u64) {
    sair_da_cpu(Estado::Dormindo(relogio::tiques() + tiques));
}

fn sair_da_cpu(estado: Estado) {
    cpu::sem_interrupcoes(|| {
        TAREFAS.com(|t| t.escala.mudar_atual(estado));
        passar_a_vez();
    });
}

// Chamado pelo tratador do relógio: o tempo da tarefa acabou, querendo ou não.
pub fn ao_tique() {
    let existe = TAREFAS.com(|t| {
        let atual = t.escala.atual();
        t.fichas.get_mut(atual).map(|ficha| ficha.tiques += 1).is_some()
    });
    if existe {
        passar_a_vez();
    }
}

// Só com as interrupções desligadas: um tique no meio da troca veria a tarefa
// nova marcada como atual, mas ainda na pilha da antiga.
fn passar_a_vez() {
    let troca = TAREFAS.com(|t| {
        let sai = t.escala.atual();
        let entra = t.escala.proxima(relogio::tiques());
        (sai != entra).then(|| (&raw mut t.fichas[sai].rsp, t.fichas[entra].rsp))
    });
    // A trava já foi solta: quem entra também precisa dela.
    if let Some((guardar_em, rsp)) = troca {
        unsafe { trocar(guardar_em, rsp) };
    }
}

// O coração da multitarefa. Entra por uma tarefa e sai por outra.
//
// Só salva estes seis: pela convenção de chamada, os outros registradores já
// foram salvos por quem chamou (o compilador ou a `entrada_comum` da IDT).
#[unsafe(naked)]
unsafe extern "C" fn trocar(guardar_em: *mut u64, rsp: u64) {
    core::arch::naked_asm!(
        "push rbp",
        "push rbx",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "mov [rdi], rsp", // a pilha de quem sai fica anotada na ficha
        "mov rsp, rsi",   // daqui para baixo já é a pilha de quem entra
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop rbx",
        "pop rbp",
        "ret", // volta para onde QUEM ENTRA tinha parado
    );
}

pub fn listar() -> Vec<Resumo> {
    TAREFAS.com(|t| {
        let resumo = |(numero, ficha): (usize, &Ficha)| Resumo {
            numero,
            nome: ficha.nome,
            estado: t.escala.estado(numero),
            tiques: ficha.tiques,
        };
        t.fichas.iter().enumerate().map(resumo).collect()
    })
}

// Para o diagnóstico de erros: de quem é a pilha que estourou neste endereço?
// Usa `tentar` porque o erro pode ter acontecido com a trava na mão.
pub fn estourou_a_pilha(endereco: u64) -> Option<&'static str> {
    let numero = pilha::dona_da_guarda(endereco)?;
    TAREFAS.tentar(|t| t.fichas.get(numero).map(|ficha| ficha.nome)).flatten()
}
