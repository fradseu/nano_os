// Portas de I/O: o "interfone" do x86. Endereços de 0 a 65.535, separados da
// memória, acessados só pelas instruções in e out.
//
// Antes estas funções moravam no serial.rs. Agora o PIC e o relógio também
// precisam delas, então ganharam um módulo próprio: um lugar só sabe falar
// com portas, e quem precisa importa daqui em vez de copiar.

pub unsafe fn outb(porta: u16, valor: u8) {
    unsafe {
        core::arch::asm!(
            "out dx, al",
            in("dx") porta,
            in("al") valor,
            options(nomem, nostack, preserves_flags)
        );
    }
}

pub unsafe fn inb(porta: u16) -> u8 {
    let valor: u8;
    unsafe {
        core::arch::asm!(
            "in al, dx",
            out("al") valor,
            in("dx") porta,
            options(nomem, nostack, preserves_flags)
        );
    }
    valor
}

// Chips antigos como o PIC precisam de um instante entre um comando e outro.
// Escrever na porta 0x80 (sem uso, era dos códigos de POST da BIOS) gasta
// cerca de 1 microssegundo: é o "conta até três" do hardware.
pub unsafe fn esperar() {
    unsafe { outb(0x80, 0) };
}
