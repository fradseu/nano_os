// IDT (Interrupt Descriptor Table): a tabela que diz à CPU para onde pular
// quando acontece cada uma das 256 interrupções ou exceções possíveis.
// Sem ela, qualquer exceção vira #GP -> double fault -> triple fault (reinício).

use core::mem::size_of;

use crate::serial;

// Uma entrada tem 16 bytes, no formato exigido pela Intel. O endereço do
// tratador vem fatiado em três pedaços por herança da era 16/32 bits.
// "packed" porque a CPU lê byte a byte nessa ordem, sem espaços.
#[repr(C, packed)]
#[derive(Clone, Copy)]
struct EntradaIdt {
    endereco_baixo: u16, // bits 0..15 do endereço do tratador
    seletor: u16,        // qual segmento de código usar (o 0x08 da nossa GDT)
    ist: u8,             // pilha alternativa (0 = usar a pilha atual)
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
}

// Mesmo formato do ponteiro do lgdt: tamanho - 1 e endereço da tabela.
#[repr(C, packed)]
struct PonteiroTabela {
    limite: u16,
    base: u64,
}

// O que a CPU empilha sozinha antes de pular para o tratador (exceções sem
// código de erro). Lido de baixo para cima na pilha: RIP é o último empilhado.
#[repr(C)]
pub struct QuadroInterrupcao {
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}

static mut IDT: [EntradaIdt; 256] = [EntradaIdt::vazia(); 256];

pub fn init() {
    unsafe {
        // &raw mut: pega o endereço sem criar uma referência &mut para o
        // static mut, que o Rust 2024 proíbe por ser fácil de dar errado.
        let idt = &raw mut IDT;
        (*idt)[3].apontar(stub_breakpoint as *const () as u64);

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

    serial::write_str("idt: carregada (256 entradas, #BP na 3)\n");
}

// A CPU pula direto para cá, no meio de qualquer código. Não é uma função
// normal: "naked" = sem prólogo nem epílogo gerados pelo compilador. Por isso
// salvamos à mão os registradores que uma função Rust pode estragar.
#[unsafe(naked)]
extern "C" fn stub_breakpoint() {
    core::arch::naked_asm!(
        "push rax",
        "push rcx",
        "push rdx",
        "push rsi",
        "push rdi",
        "push r8",
        "push r9",
        "push r10",
        "push r11",            // 9 registradores = 72 bytes
        "lea rdi, [rsp + 72]", // 1º argumento: o quadro que a CPU empilhou
        "cld",                 // a convenção de chamada exige a flag de direção zerada
        "call {tratar}",       // pilha alinhada em 16: 40 (CPU) + 72 (nós) = 112
        "pop r11",
        "pop r10",
        "pop r9",
        "pop r8",
        "pop rdi",
        "pop rsi",
        "pop rdx",
        "pop rcx",
        "pop rax",
        "iretq", // volta para onde o RIP empilhado aponta (no #BP, depois do int3)
        tratar = sym tratar_breakpoint,
    );
}

extern "C" fn tratar_breakpoint(quadro: &QuadroInterrupcao) {
    serial::write_str("EXCECAO #BP (breakpoint) em RIP=");
    serial::write_u64_hex(quadro.rip);
    serial::write_str("\n");
}
