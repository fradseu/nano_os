// Framebuffer: a região de memória que vira os pixels da tela. Este módulo só
// sabe pintar pixel e retângulo. Letra é assunto do `tela`.

use limine::request::FramebufferRequest;

#[used]
#[unsafe(link_section = ".requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();

// 0x00RRGGBB, o formato comum de 32 bits: na memória fica B, G, R, 0.
pub type Cor = u32;

#[derive(Clone, Copy, Debug)]
pub enum Erro {
    SemResposta,
    SemTela,
    BppDiferenteDe32,
}

pub struct Quadro {
    inicio: *mut u8,
    largura: usize,
    altura: usize,
    pitch: usize, // bytes por linha: pode ser maior que largura * 4
}

// Seguro: o ponteiro é para memória de vídeo, que vale em qualquer contexto.
unsafe impl Send for Quadro {}

impl Quadro {
    pub fn obter() -> Result<Self, Erro> {
        let resposta = FRAMEBUFFER_REQUEST.get_response().ok_or(Erro::SemResposta)?;
        let fb = resposta.framebuffers().next().ok_or(Erro::SemTela)?;
        if fb.bpp() != 32 {
            return Err(Erro::BppDiferenteDe32);
        }
        Ok(Quadro {
            inicio: fb.addr(),
            largura: fb.width() as usize,
            altura: fb.height() as usize,
            pitch: fb.pitch() as usize,
        })
    }

    pub fn largura(&self) -> usize {
        self.largura
    }

    pub fn altura(&self) -> usize {
        self.altura
    }

    pub fn pixel(&mut self, x: usize, y: usize, cor: Cor) {
        // A regra mora aqui: fora da tela, não escreve. Quem desenha não
        // precisa lembrar dela.
        if x < self.largura && y < self.altura {
            unsafe { self.inicio.add(y * self.pitch + x * 4).cast::<u32>().write_volatile(cor) };
        }
    }

    pub fn retangulo(&mut self, x: usize, y: usize, largura: usize, altura: usize, cor: Cor) {
        for py in y..y.saturating_add(altura).min(self.altura) {
            for px in x..x.saturating_add(largura).min(self.largura) {
                self.pixel(px, py, cor);
            }
        }
    }
}
