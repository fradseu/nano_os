// Terminal: a tarefa que conversa com quem está no teclado. Cada peça faz uma
// coisa: teclado = bytes, layout = byte vira letra, linha = letras viram linha.

use alloc::format;

use crate::escalonador::Estado;
use crate::layout::Interpretador;
use crate::linha::{Evento, Linha};
use crate::{relogio, saida, tarefa, teclado};

// De quanto em quanto tempo olha a fila do teclado: 20 ms, ninguém percebe.
const INTERVALO: u64 = 2;

pub fn rodar() {
    let mut interpretador = Interpretador::novo();
    let mut linha = Linha::nova();
    saida::escrever("> ");
    loop {
        while let Some(scancode) = teclado::ler_scancode() {
            if let Some(caractere) = interpretador.processar(scancode) {
                mostrar(linha.receber(caractere));
            }
        }
        tarefa::dormir(INTERVALO);
    }
}

// O eco: mostra na hora o que foi digitado, como qualquer terminal.
fn mostrar(evento: Evento) {
    match evento {
        Evento::Nada => {}
        Evento::Entrou(caractere) => saida::escrever(caractere.encode_utf8(&mut [0; 4])),
        Evento::Apagou => saida::escrever("\x08 \x08"),
        Evento::Pronta(texto) => {
            saida::escrever("\n");
            executar(texto);
            saida::escrever("> ");
        }
    }
}

fn executar(texto: &str) {
    match texto {
        "tarefas" => listar(),
        "laco" => match tarefa::criar("laco", laco) {
            Ok(numero) => saida::escrever(&format!("tarefa {numero} criada, num laco sem fim\n")),
            Err(erro) => saida::escrever(&format!("nao consegui criar a tarefa: {erro:?}\n")),
        },
        _ => {
            let (segundos, centesimos) =
                (relogio::tiques() / relogio::TIQUES_POR_SEGUNDO, relogio::tiques() % relogio::TIQUES_POR_SEGUNDO);
            saida::escrever(&format!("[{segundos}.{centesimos:02} s] voce digitou: {texto}\n"));
        }
    }
}

// A pior tarefa possível: nunca termina e nunca cede. Serve para ver que, mesmo
// assim, o terminal continua respondendo.
fn laco() {
    loop {
        core::hint::spin_loop();
    }
}

fn listar() {
    let total = relogio::tiques().max(1);
    for t in tarefa::listar() {
        let estado = match t.estado {
            Estado::Pronta => "pronta",
            Estado::Dormindo(_) => "dormindo",
            Estado::Terminada => "terminada",
        };
        let cpu = t.tiques * 100 / total;
        saida::escrever(&format!("{:>3}  {:<10} {estado:<10} {:>6} tiques {cpu:>3}%\n", t.numero, t.nome, t.tiques));
    }
}
