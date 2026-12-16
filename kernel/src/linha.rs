// Editor de linha: junta os caracteres até o Enter, como o terminal faz
// antes de entregar o comando. Backspace apaga o último.
//
// Não sabe nada de teclado nem de serial: recebe caracteres e devolve a
// linha pronta. Por isso, no futuro, a mesma lógica serve para o que vier
// pela serial também.

const TAMANHO_MAXIMO: usize = 80;

pub struct Linha {
    texto: [u8; TAMANHO_MAXIMO],
    tamanho: usize,
}

impl Linha {
    pub const fn nova() -> Self {
        Linha { texto: [0; TAMANHO_MAXIMO], tamanho: 0 }
    }

    // Recebe um caractere. No Enter, devolve a linha completa e já começa
    // uma nova; nos outros casos, devolve None.
    pub fn receber(&mut self, caractere: u8) -> Option<&str> {
        match caractere {
            b'\n' => {
                let tamanho = self.tamanho;
                self.tamanho = 0;
                // Só guardamos ASCII, que é UTF-8 válido; o "?" nunca deveria aparecer.
                Some(core::str::from_utf8(&self.texto[..tamanho]).unwrap_or("?"))
            }
            0x08 => {
                self.tamanho = self.tamanho.saturating_sub(1);
                None
            }
            c if c.is_ascii() && !c.is_ascii_control() => {
                // Linha cheia: ignora o resto em vez de estourar o vetor.
                if self.tamanho < TAMANHO_MAXIMO {
                    self.texto[self.tamanho] = c;
                    self.tamanho += 1;
                }
                None
            }
            _ => None,
        }
    }
}
