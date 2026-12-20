// Tela: liga as três peças. A `fonte` diz como é a letra, o `console` diz onde
// ela fica e o `framebuffer` acende os pixels.

use core::fmt::Write;

use crate::console::{Console, Pintor};
use crate::fonte;
use crate::framebuffer::{Cor, Erro, Quadro};
use crate::saida::Saida;
use crate::tarefa;
use crate::trava::Trava;

const FUNDO: Cor = 0x000D_1117;
const TEXTO: Cor = 0x00E6_EDF3;
const AZUL: Cor = 0x003B_82F6; // o mesmo do retângulo do capítulo 7

// O desenho tem 8 linhas e cada uma é pintada duas vezes: 8x16 fica mais legível.
const LARGURA_CELULA: usize = fonte::LARGURA;
const ALTURA_CELULA: usize = fonte::ALTURA * 2;
const ALTURA_BARRA: usize = ALTURA_CELULA * 2;

static TELA: Trava<Option<Console<Letras>>> = Trava::nova(None);

struct Letras {
    quadro: Quadro,
}

impl Letras {
    fn letra(&mut self, x: usize, y: usize, caractere: u8, cor: Cor, fundo: Cor) {
        let desenho = fonte::desenho(caractere);
        for dy in 0..ALTURA_CELULA {
            let pontos = desenho[dy / 2];
            for dx in 0..LARGURA_CELULA {
                let aceso = pontos >> dx & 1 == 1;
                self.quadro.pixel(x + dx, y + dy, if aceso { cor } else { fundo });
            }
        }
    }
}

impl Pintor for Letras {
    fn pintar(&mut self, coluna: usize, linha: usize, caractere: u8, cursor: bool) {
        let (cor, fundo) = if cursor { (FUNDO, TEXTO) } else { (TEXTO, FUNDO) };
        let (x, y) = (coluna * LARGURA_CELULA, ALTURA_BARRA + linha * ALTURA_CELULA);
        self.letra(x, y, caractere, cor, fundo);
    }
}

// Precisa do heap: é nele que o console guarda a cópia da página.
pub fn init() -> Result<(), Erro> {
    let mut quadro = Quadro::obter()?;
    let (largura, altura) = (quadro.largura(), quadro.altura());
    quadro.retangulo(0, 0, largura, altura, FUNDO);
    quadro.retangulo(0, 0, largura, ALTURA_BARRA, AZUL);

    let mut letras = Letras { quadro };
    for (posicao, caractere) in b"nano_os".iter().enumerate() {
        letras.letra((posicao + 1) * LARGURA_CELULA, ALTURA_CELULA / 2, *caractere, TEXTO, AZUL);
    }

    let colunas = largura / LARGURA_CELULA;
    let linhas = altura.saturating_sub(ALTURA_BARRA) / ALTURA_CELULA;
    let console = Console::novo(letras, colunas, linhas);
    TELA.tentar(|tela| *tela = Some(console));

    let _ = writeln!(Saida, "tela: {largura}x{altura}, {colunas} colunas x {linhas} linhas");
    Ok(())
}

// Se outra tarefa estiver desenhando, espera a vez. Num tratador ou num panic
// não dá para esperar: aí este texto só sai na serial.
pub fn escrever(texto: &str) {
    TELA.esperar(tarefa::ceder, |tela| {
        if let Some(console) = tela {
            console.escrever(texto);
        }
    });
}

// No canto direito da barra azul.
pub fn escrever_na_barra(texto: &str) {
    TELA.esperar(tarefa::ceder, |tela| {
        if let Some(console) = tela {
            let letras = console.pintor();
            let inicio = (letras.quadro.largura() / LARGURA_CELULA).saturating_sub(texto.len() + 1);
            for (posicao, caractere) in texto.bytes().enumerate() {
                letras.letra((inicio + posicao) * LARGURA_CELULA, ALTURA_CELULA / 2, caractere, TEXTO, AZUL);
            }
        }
    });
}
