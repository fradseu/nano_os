// IDT (Interrupt Descriptor Table): a tabela que diz à CPU para onde pular
// em cada uma das 256 interrupções ou exceções possíveis.
//
// As 32 primeiras (0..31) são exceções da própria CPU, de três tipos:
// - trap: a CPU empilha o endereço da PRÓXIMA instrução. Voltar com iretq
//   significa seguir em frente (o "Resume Next"). Ex.: #BP (int3).
// - fault: a CPU empilha o endereço da instrução QUE FALHOU. Voltar significa
//   tentar de novo (o "Resume"). Só faz sentido se o tratador consertou a
//   causa, como um page fault que mapeia a página que faltava. Ex.: #UD, #GP, #PF.
// - abort: o estado ficou inconsistente e não há como voltar. Ex.: #DF.
//
// De 32 em diante vêm as interrupções de HARDWARE (IRQs), que o PIC entrega
// nos vetores 32..47. Elas não são erro: são o mundo de fora pedindo atenção.

use core::fmt::Write;
use core::mem::size_of;

use crate::serial::{self, Serial};
use crate::{paginacao, pic, relogio, teclado, tss};

// Vetor de cada aparelho: a IRQ n do PIC chega no vetor VETOR_BASE + n.
const VETOR_RELOGIO: u64 = pic::VETOR_BASE as u64; // IRQ 0
const VETOR_TECLADO: u64 = pic::VETOR_BASE as u64 + 1; // IRQ 1

// Uma entrada tem 16 bytes, no formato exigido pela Intel. O endereço do
// tratador vem fatiado em três pedaços por herança da era 16/32 bits.
// "packed" porque a CPU lê byte a byte nessa ordem, sem espaços.
#[repr(C, packed)]
#[derive(Clone, Copy)]
struct EntradaIdt {
    endereco_baixo: u16, // bits 0..15 do endereço do tratador
    seletor: u16,        // qual segmento de código usar (o 0x08 da nossa GDT)
    ist: u8,             // pilha de emergência: 0 = a atual, 1..7 = IST1..IST7 da TSS
    tipo: u8,            // presente? anel? tipo de porta?
    endereco_meio: u16,  // bits 16..31
    endereco_alto: u32,  // bits 32..63
    reservado: u32,      // tem que ser zero
}

impl EntradaIdt {
    // Entrada "não presente": se a CPU cair aqui, ela gera #GP.
    const fn vazia() -> Self {
        EntradaIdt {
            endereco_baixo: 0,
            seletor: 0,
            ist: 0,
            tipo: 0,
            endereco_meio: 0,
            endereco_alto: 0,
            reservado: 0,
        }
    }

    fn apontar(&mut self, endereco: u64) {
        self.endereco_baixo = endereco as u16;
        self.endereco_meio = (endereco >> 16) as u16;
        self.endereco_alto = (endereco >> 32) as u32;
        self.seletor = 0x08;
        self.ist = 0;
        // 0x8E = 1000_1110: presente (1), anel 0 (00), 0, interrupt gate (1110).
        // "Interrupt gate" desliga as interrupções ao entrar no tratador.
        self.tipo = 0x8E;
        self.reservado = 0;
    }

    // Pede à CPU que troque para a pilha IST n da TSS antes de empilhar
    // qualquer coisa ao entrar neste tratador.
    fn usar_pilha_de_emergencia(&mut self, ist: u8) {
        self.ist = ist;
    }
}

// Mesmo formato do ponteiro do lgdt: tamanho - 1 e endereço da tabela.
#[repr(C, packed)]
struct PonteiroTabela {
    limite: u16,
    base: u64,
}

// Tudo o que fica na pilha quando o tratador em Rust é chamado, do endereço
// mais baixo (o último empilhado) para o mais alto (o primeiro):
// - r11..rax: salvos pela entrada_comum;
// - vetor e codigo_erro: empilhados pelo stub de cada exceção;
// - rip..ss: empilhados pela própria CPU ao entrar na exceção.
#[repr(C)]
struct Contexto {
    r11: u64,
    r10: u64,
    r9: u64,
    r8: u64,
    rdi: u64,
    rsi: u64,
    rdx: u64,
    rcx: u64,
    rax: u64,
    vetor: u64,
    codigo_erro: u64,
    rip: u64,
    cs: u64,
    rflags: u64,
    rsp: u64,
    ss: u64,
}

const NOMES: [&str; 22] = [
    "#DE divisao por zero",
    "#DB depuracao",
    "NMI interrupcao nao mascaravel",
    "#BP breakpoint",
    "#OF overflow",
    "#BR fora dos limites",
    "#UD instrucao invalida",
    "#NM sem FPU",
    "#DF double fault",
    "(antigo, nao usado)",
    "#TS TSS invalida",
    "#NP segmento ausente",
    "#SS erro na pilha",
    "#GP protecao geral",
    "#PF page fault",
    "(reservado)",
    "#MF erro de FPU x87",
    "#AC alinhamento",
    "#MC machine check",
    "#XM erro de SIMD",
    "#VE virtualizacao",
    "#CP protecao de controle",
];

static mut IDT: [EntradaIdt; 256] = [EntradaIdt::vazia(); 256];

// Algumas exceções fazem a CPU empilhar um código de erro e outras não. Para
// o tratador em Rust ver sempre o mesmo formato de pilha, o stub das que não
// têm código empilha um 0 falso. Depois cada stub empilha o próprio número
// (o vetor) e salta para a entrada comum.
macro_rules! stub_sem_codigo {
    ($nome:ident, $vetor:literal) => {
        #[unsafe(naked)]
        extern "C" fn $nome() {
            core::arch::naked_asm!(
                "push 0",
                "push {vetor}",
                "jmp {comum}",
                vetor = const $vetor,
                comum = sym entrada_comum,
            );
        }
    };
}

macro_rules! stub_com_codigo {
    ($nome:ident, $vetor:literal) => {
        #[unsafe(naked)]
        extern "C" fn $nome() {
            core::arch::naked_asm!(
                "push {vetor}",
                "jmp {comum}",
                vetor = const $vetor,
                comum = sym entrada_comum,
            );
        }
    };
}

stub_sem_codigo!(excecao_00, 0);
stub_sem_codigo!(excecao_01, 1);
stub_sem_codigo!(excecao_02, 2);
stub_sem_codigo!(excecao_03, 3);
stub_sem_codigo!(excecao_04, 4);
stub_sem_codigo!(excecao_05, 5);
stub_sem_codigo!(excecao_06, 6);
stub_sem_codigo!(excecao_07, 7);
stub_com_codigo!(excecao_08, 8);
stub_com_codigo!(excecao_10, 10);
stub_com_codigo!(excecao_11, 11);
stub_com_codigo!(excecao_12, 12);
stub_com_codigo!(excecao_13, 13);
stub_com_codigo!(excecao_14, 14);
stub_sem_codigo!(excecao_16, 16);
stub_com_codigo!(excecao_17, 17);
stub_sem_codigo!(excecao_18, 18);
stub_sem_codigo!(excecao_19, 19);
stub_sem_codigo!(excecao_20, 20);
stub_com_codigo!(excecao_21, 21);
// Interrupções de hardware nunca têm código de erro.
stub_sem_codigo!(irq_00, 32); // relógio
stub_sem_codigo!(irq_01, 33); // teclado

pub fn init() {
    // A 9 (coprocessador antigo) e a 15 (reservada) nunca acontecem num
    // x86_64 moderno: ficam vazias.
    let stubs: [(usize, extern "C" fn()); 20] = [
        (0, excecao_00),
        (1, excecao_01),
        (2, excecao_02),
        (3, excecao_03),
        (4, excecao_04),
        (5, excecao_05),
        (6, excecao_06),
        (7, excecao_07),
        (8, excecao_08),
        (10, excecao_10),
        (11, excecao_11),
        (12, excecao_12),
        (13, excecao_13),
        (14, excecao_14),
        (16, excecao_16),
        (17, excecao_17),
        (18, excecao_18),
        (19, excecao_19),
        (20, excecao_20),
        (21, excecao_21),
    ];

    unsafe {
        // &raw mut: pega o endereço sem criar uma referência &mut para o
        // static mut, que o Rust 2024 proíbe por ser fácil de dar errado.
        let idt = &raw mut IDT;
        for (vetor, stub) in stubs {
            (*idt)[vetor].apontar(stub as usize as u64);
        }

        // O double fault acontece justamente quando a CPU não conseguiu
        // entregar outra exceção, e o motivo mais comum é a pilha quebrada.
        // Se ele usasse a mesma pilha, falharia de novo: triple fault, reset.
        (*idt)[8].usar_pilha_de_emergencia(tss::IST_DOUBLE_FAULT);

        // Mesmo jeito do laço acima: primeiro vira ponteiro de função, depois
        // número. Converter o nome da função direto para número é ambíguo.
        let irqs: [(u64, extern "C" fn()); 2] = [(VETOR_RELOGIO, irq_00), (VETOR_TECLADO, irq_01)];
        for (vetor, stub) in irqs {
            (*idt)[vetor as usize].apontar(stub as usize as u64);
        }

        let ponteiro = PonteiroTabela {
            limite: (size_of::<[EntradaIdt; 256]>() - 1) as u16,
            base: idt as u64,
        };

        core::arch::asm!(
            "lidt [{}]",
            in(reg) &ponteiro,
            options(readonly, nostack, preserves_flags)
        );
    }

    serial::write_str("idt: carregada (20 excecoes da CPU, #DF na IST1, IRQs 0 e 1 nos vetores 32 e 33)\n");
}

// sti = "set interrupt flag": a partir daqui a CPU aceita interrupções de
// hardware. Só pode ser chamado com a IDT carregada e o PIC remapeado; antes
// disso, uma IRQ cairia num vetor sem tratador (ou num de exceção).
pub fn ligar_interrupcoes() {
    unsafe {
        core::arch::asm!("sti", options(nomem, nostack));
    }
    serial::write_str("cpu: interrupcoes de hardware ligadas (sti)\n");
}

// Todos os stubs caem aqui. Não é uma função normal: "naked" = sem prólogo nem
// epílogo gerados pelo compilador. Salvamos à mão os registradores que uma
// função Rust pode estragar, chamamos o tratador e desfazemos tudo na volta.
#[unsafe(naked)]
extern "C" fn entrada_comum() {
    core::arch::naked_asm!(
        "push rax",
        "push rcx",
        "push rdx",
        "push rsi",
        "push rdi",
        "push r8",
        "push r9",
        "push r10",
        "push r11",
        "mov rdi, rsp", // 1º argumento: o Contexto inteiro, a partir do r11
        "cld",          // a convenção de chamada exige a flag de direção zerada
        // Pilha alinhada em 16 para o call: 40 (CPU) + 16 (código e vetor) + 72 (nós) = 128.
        "call {tratar}",
        "pop r11",
        "pop r10",
        "pop r9",
        "pop r8",
        "pop rdi",
        "pop rsi",
        "pop rdx",
        "pop rcx",
        "pop rax",
        "add rsp, 16", // descarta vetor e código de erro: o iretq não os espera
        "iretq",
        tratar = sym tratar_interrupcao,
    );
}

extern "C" fn tratar_interrupcao(ctx: &mut Contexto) {
    // Interrupções de hardware primeiro: são as mais frequentes (100 por
    // segundo só o relógio) e não são erro nenhum. O despachante só decide
    // QUEM atende; o trabalho de cada aparelho fica no módulo dele.
    match ctx.vetor {
        VETOR_RELOGIO => {
            relogio::tique();
            pic::fim_de_interrupcao(0);
            return;
        }
        VETOR_TECLADO => {
            teclado::ao_receber_irq();
            pic::fim_de_interrupcao(1);
            return;
        }
        _ => {}
    }

    let nome = NOMES.get(ctx.vetor as usize).copied().unwrap_or("desconhecida");

    // O breakpoint é um trap: o RIP já aponta para depois do int3, então
    // voltar é seguro e o kernel continua de onde parou.
    if ctx.vetor == 3 {
        let _ = writeln!(Serial, "EXCECAO {nome} (trap) em RIP={:#x}: seguindo em frente", ctx.rip);
        return;
    }

    let _ = writeln!(Serial, "\nEXCECAO {nome} (vetor {})", ctx.vetor);
    let _ = writeln!(Serial, "  RIP={:#x}  codigo de erro={:#x}", ctx.rip, ctx.codigo_erro);
    let _ = writeln!(Serial, "  RSP={:#x}  RFLAGS={:#x}  CS={:#x}", ctx.rsp, ctx.rflags, ctx.cs);

    if ctx.vetor == 8 {
        // O RSP acima é o da hora do erro (a pilha quebrada). Este aqui é o
        // de agora: tem que cair dentro da pilha de emergência da TSS.
        let rsp_agora: u64;
        unsafe {
            core::arch::asm!("mov {}, rsp", out(reg) rsp_agora, options(nomem, nostack, preserves_flags));
        }
        let _ = writeln!(Serial, "  tratador rodando na pilha de emergencia: RSP agora={rsp_agora:#x}");
    }

    if ctx.vetor == 14 {
        // No page fault, o CR2 guarda o endereço que o código tentou acessar.
        let cr2: u64;
        unsafe {
            core::arch::asm!("mov {}, cr2", out(reg) cr2, options(nomem, nostack, preserves_flags));
        }
        let e = ctx.codigo_erro;
        let _ = writeln!(Serial, "  endereco acessado (CR2)={cr2:#x}");
        let _ = writeln!(
            Serial,
            "  causa: {} {}",
            if e & 1 != 0 { "violacao de protecao" } else { "pagina nao mapeada" },
            if e & 2 != 0 { "(escrita)" } else { "(leitura)" }
        );
        // Em que andar das tabelas a tradução parou?
        paginacao::mostrar_caminho(cr2);
    }

    // Fault ou abort: o RIP aponta para a instrução que falhou. Voltar sem
    // consertar a causa só repetiria o erro para sempre. Ainda não sabemos
    // consertar nada, então paramos mostrando o diagnóstico.
    let _ = writeln!(Serial, "  fault/abort: voltar repetiria o erro. Parando a CPU.");
    parar_cpu();
}

fn parar_cpu() -> ! {
    loop {
        unsafe {
            core::arch::asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}
