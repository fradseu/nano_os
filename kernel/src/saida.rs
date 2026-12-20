// Saída: por onde o kernel fala. Quem escreve usa `Saida` e não sabe para onde
// o texto vai. Um destino novo (um arquivo, a rede) entra só aqui.

use core::fmt;

use crate::trava::Trava;
use crate::{serial, tarefa, tela};

// De quem é a vez de falar. Sem isto, duas tarefas misturariam as letras. Vale
// por chamada: uma tarefa monta a linha inteira (format!) e escreve de uma vez.
static VEZ: Trava<()> = Trava::nova(());

pub fn escrever(texto: &str) {
    let falou = VEZ.esperar(tarefa::ceder, |()| {
        // A serial vem primeiro: se a tela falhar, a mensagem já saiu.
        serial::write_str(texto);
        tela::escrever(texto);
    });
    // Um erro não espera a vez: fala por cima, mas fala.
    if falou.is_none() {
        serial::write_str(texto);
        tela::escrever(texto);
    }
}

// Para usar com write!/writeln!, que formatam com {}.
pub struct Saida;

impl fmt::Write for Saida {
    fn write_str(&mut self, texto: &str) -> fmt::Result {
        escrever(texto);
        Ok(())
    }
}
