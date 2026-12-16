use core::mem::size_of;

use crate::serial;
use crate::tss::{self, Tss};

const KERNEL_CODE_SEL: u16 = 0x08;
const KERNEL_DATA_SEL: u16 = 0x10;
// O descritor da TSS ocupa as entradas 3 e 4 (16 bytes): seletor 3 * 8 = 0x18.
const TSS_SEL: u16 = 0x18;

#[repr(C, packed)]
struct DescriptorTablePointer {
    limit: u16,
    base: u64,
}

#[repr(C, align(16))]
struct Gdt {
    entries: [u64; 5],
}

// Descritor de codigo 64-bit (DPL=0, Present=1, Code=1, Readable=1, LongMode=1)
const fn code_segment_64() -> u64 {
    let access: u64 = 0b1001_1010; // P=1, DPL=00, S=1, E=1, DC=0, RW=1, A=0
    let flags: u64 = 0b0010;      // G=0, D=0, L=1, AVL=0
    (access << 40) | (flags << 52)
}

// Descritor de dados 64-bit (DPL=0, Present=1, Data=1, Writable=1)
const fn data_segment_64() -> u64 {
    let access: u64 = 0b1001_0010; // P=1, DPL=00, S=1, E=0, DC=0, RW=1, A=0
    let flags: u64 = 0b0000;
    (access << 40) | (flags << 52)
}

// Descritor de TSS: um "segmento de sistema" de 16 bytes. O endereço da TSS
// vem fatiado (bits 0..23, 24..31 e 32..63), herança da era 32 bits, igual ao
// endereço do tratador na IDT.
const fn tss_segment(base: u64) -> [u64; 2] {
    let limit = (size_of::<Tss>() - 1) as u64;
    let access: u64 = 0b1000_1001; // P=1, DPL=00, S=0 (sistema), tipo 1001 = TSS 64-bit livre
    let low = (limit & 0xFFFF)
        | ((base & 0xFF_FFFF) << 16)
        | (access << 40)
        | (((base >> 24) & 0xFF) << 56);
    let high = base >> 32;
    [low, high]
}

// As duas ultimas entradas so ganham valor no init: o endereco da TSS so e
// conhecido em tempo de execucao.
static mut GDT: Gdt = Gdt {
    entries: [0, code_segment_64(), data_segment_64(), 0, 0],
};

pub fn init() {
    // A TSS precisa estar pronta antes de entrar na GDT. Chamando daqui, a
    // ordem certa fica garantida e o main nem precisa saber dela.
    let tss_base = tss::init();

    unsafe {
        let gdt = &raw mut GDT;
        let [tss_low, tss_high] = tss_segment(tss_base);
        (*gdt).entries[3] = tss_low;
        (*gdt).entries[4] = tss_high;

        let gdt_ptr = DescriptorTablePointer {
            limit: (size_of::<Gdt>() - 1) as u16,
            base: gdt as u64,
        };

        core::arch::asm!(
            "lgdt [{ptr}]",
            "push {code_sel:r}",
            "lea {tmp}, [rip + 2f]",
            "push {tmp}",
            "retfq",
            "2:",
            "mov ax, {data_sel:x}",
            "mov ds, ax",
            "mov es, ax",
            "mov ss, ax",
            "xor eax, eax",
            "mov fs, ax",
            "mov gs, ax",
            ptr = in(reg) &gdt_ptr,
            code_sel = in(reg) (KERNEL_CODE_SEL as u64),
            data_sel = in(reg) (KERNEL_DATA_SEL as u64),
            tmp = lateout(reg) _,
            out("rax") _,
            options(preserves_flags)
        );

        // ltr = "load task register": diz a CPU qual descritor da GDT e a TSS.
        // A partir daqui ela sabe onde estao as pilhas de emergencia.
        core::arch::asm!("ltr {0:x}", in(reg) TSS_SEL, options(nostack, preserves_flags));
    }

    serial::write_str("gdt: carregada (CS=0x08, DS/SS=0x10, TSS=0x18)\n");
}
