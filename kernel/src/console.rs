// Console: transforma um fluxo de texto numa página de linhas e colunas.
//
// Aqui moram as regras: onde está o cursor, quando a linha quebra, o que some
// quando a página enche. Não sabe o que é pixel: quem pinta é um `Pintor`.
// Por isso esta lógica roda e é testada no Linux, fora do kernel.

use alloc::vec;
use alloc::vec::Vec;

use crate::fonte::DESCONHECIDO;

pub trait Pintor {
    // Pinta um caractere na célula. `cursor` = com as cores trocadas.
    fn pintar(&mut self, coluna: usize, linha: usize, caractere: u8, cursor: bool);
}

pub struct Console<P: Pintor> {
    pintor: P,
    // Cópia do que está na tela. Ler daqui é rápido; ler da memória de vídeo
    // costuma ser muito lento num PC de verdade.
    celulas: Vec<u8>,
    colunas: usize,
    linhas: usize,
    coluna: usize,
    linha: usize,
}

impl<P: Pintor> Console<P> {
    // A única memória pedida é esta, aqui. Escrever não pede mais nada: assim
    // até o aviso de "acabou a memória" consegue aparecer na tela.
    pub fn novo(pintor: P, colunas: usize, linhas: usize) -> Self {
        assert!(colunas > 0 && linhas > 0, "console: tela pequena demais");
        Console { pintor, celulas: vec![b' '; colunas * linhas], colunas, linhas, coluna: 0, linha: 0 }
    }

    // Para desenhar fora da página, como na barra do alto.
    pub fn pintor(&mut self) -> &mut P {
        &mut self.pintor
    }

    pub fn escrever(&mut self, texto: &str) {
        self.mostrar_cursor(false);
        // chars, e não bytes: em UTF-8 um "ç" são dois bytes, mas é uma letra.
        for caractere in texto.chars() {
            self.receber(caractere);
        }
        self.mostrar_cursor(true);
    }

    fn receber(&mut self, caractere: char) {
        match caractere {
            '\n' => self.nova_linha(),
            '\r' => self.coluna = 0,
            // Como nos terminais, o backspace só anda para trás; quem quer
            // apagar manda "\x08 \x08": volta, cobre com espaço, volta.
            '\x08' => self.coluna = self.coluna.saturating_sub(1),
            c => {
                // A quebra espera a próxima letra: uma linha que enche
                // justinho não deixa uma linha vazia embaixo.
                if self.coluna == self.colunas {
                    self.nova_linha();
                }
                let desenhavel = c == ' ' || c.is_ascii_graphic();
                let byte = if desenhavel { c as u8 } else { DESCONHECIDO };
                self.trocar(self.linha * self.colunas + self.coluna, byte);
                self.coluna += 1;
            }
        }
    }

    fn nova_linha(&mut self) {
        self.coluna = 0;
        if self.linha + 1 < self.linhas {
            self.linha += 1;
        } else {
            self.rolar();
        }
    }

    // Cada célula recebe o que estava na linha de baixo. A última fica vazia.
    fn rolar(&mut self) {
        for posicao in 0..self.celulas.len() {
            let de_baixo = self.celulas.get(posicao + self.colunas).copied().unwrap_or(b' ');
            self.trocar(posicao, de_baixo);
        }
    }

    // Só pinta se mudou. Pintar é a parte cara: são 128 pixels por letra.
    fn trocar(&mut self, posicao: usize, caractere: u8) {
        if self.celulas[posicao] != caractere {
            self.celulas[posicao] = caractere;
            self.pintor.pintar(posicao % self.colunas, posicao / self.colunas, caractere, false);
        }
    }

    fn mostrar_cursor(&mut self, aceso: bool) {
        // Na beirada direita não há célula para o cursor: ele some até a quebra.
        if self.coluna < self.colunas {
            let caractere = self.celulas[self.linha * self.colunas + self.coluna];
            self.pintor.pintar(self.coluna, self.linha, caractere, aceso);
        }
    }
}
