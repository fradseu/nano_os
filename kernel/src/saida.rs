// Saída: por onde o kernel fala. Quem escreve usa `Saida` e não sabe para onde
// o texto vai. Um destino novo (um arquivo, a rede) entra só aqui.

use core::fmt;

use crate::{serial, tela};

pub fn escrever(texto: &str) {
    // A serial vem primeiro: se a tela falhar, a mensagem já saiu.
    serial::write_str(texto);
    tela::escrever(texto);
}

// Para usar com write!/writeln!, que formatam com {}.
pub struct Saida;

impl fmt::Write for Saida {
    fn write_str(&mut self, texto: &str) -> fmt::Result {
        escrever(texto);
        Ok(())
    }
}
