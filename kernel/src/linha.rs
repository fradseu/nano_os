// Editor de linha: junta os caracteres até o Enter, como o terminal faz
// antes de entregar o comando. Backspace apaga o último.
//
// Não sabe nada de teclado, serial nem tela: recebe um caractere e conta o que
// aconteceu. Quem chamou decide o que mostrar.

const TAMANHO_MAXIMO: usize = 80;

pub enum Evento<'a> {
    Nada,
    Entrou(char),
    Apagou,
    Pronta(&'a str),
}

pub struct Linha {
    texto: [u8; TAMANHO_MAXIMO],
    tamanho: usize,
}

impl Linha {
    pub const fn nova() -> Self {
        Linha { texto: [0; TAMANHO_MAXIMO], tamanho: 0 }
    }

    // No Enter, devolve a linha completa e já começa uma nova.
    pub fn receber(&mut self, caractere: u8) -> Evento<'_> {
        match caractere {
            b'\n' => {
                let tamanho = self.tamanho;
                self.tamanho = 0;
                // Só guardamos ASCII, que é UTF-8 válido; o "?" nunca deveria aparecer.
                Evento::Pronta(core::str::from_utf8(&self.texto[..tamanho]).unwrap_or("?"))
            }
            // Com a linha vazia não há o que apagar: assim o "> " fica a salvo.
            0x08 if self.tamanho > 0 => {
                self.tamanho -= 1;
                Evento::Apagou
            }
            // Linha cheia: ignora o resto em vez de estourar o vetor.
            c if (c == b' ' || c.is_ascii_graphic()) && self.tamanho < TAMANHO_MAXIMO => {
                self.texto[self.tamanho] = c;
                self.tamanho += 1;
                Evento::Entrou(c as char)
            }
            _ => Evento::Nada,
        }
    }
}
