// Barra: a tarefa que mantém o relógio no alto da tela. Acorda uma vez por
// segundo, desenha e volta a dormir.

use alloc::format;

use crate::relogio::{self, TIQUES_POR_SEGUNDO};
use crate::{tarefa, tela};

pub fn rodar() {
    loop {
        let segundos = relogio::tiques() / TIQUES_POR_SEGUNDO;
        let (horas, minutos) = (segundos / 3600, segundos / 60 % 60);
        tela::escrever_na_barra(&format!("ligado ha {horas:02}:{minutos:02}:{:02}", segundos % 60));
        // Dorme só o que falta para o próximo segundo cheio: assim não atrasa.
        tarefa::dormir(TIQUES_POR_SEGUNDO - relogio::tiques() % TIQUES_POR_SEGUNDO);
    }
}
