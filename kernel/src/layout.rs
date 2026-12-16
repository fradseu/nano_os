// Layout do teclado: transforma scancodes (números de tecla) em caracteres.
//
// O teclado não manda letras, manda a POSIÇÃO da tecla. A mesma tecla é "q"
// num layout americano e "a" num francês. Por isso isto fica separado do
// driver: um layout ABNT2 (com ç) seria outro arquivo, sem tocar no teclado.rs.
//
// Usamos o "scancode set 1" (o que o QEMU entrega): apertar a tecla manda o
// código N; soltar manda N + 0x80.

// Layout americano (US), códigos 0x00..0x39. Os tipos [u8; 58] fazem o
// compilador conferir que as duas tabelas têm exatamente o mesmo tamanho.
// \0 = tecla sem caractere (Ctrl, Shift, Alt); \x08 = Backspace.
const NORMAL: &[u8; 58] =
    b"\0\x1b1234567890-=\x08\tqwertyuiop[]\n\0asdfghjkl;'`\0\\zxcvbnm,./\0*\0 ";
const COM_SHIFT: &[u8; 58] =
    b"\0\x1b!@#$%^&*()_+\x08\tQWERTYUIOP{}\n\0ASDFGHJKL:\"~\0|ZXCVBNM<>?\0*\0 ";

const SHIFT_ESQUERDO: u8 = 0x2A;
const SHIFT_DIREITO: u8 = 0x36;
const SOLTOU: u8 = 0x80;
const SHIFT_ESQUERDO_SOLTO: u8 = SHIFT_ESQUERDO | SOLTOU; // 0xAA
const SHIFT_DIREITO_SOLTO: u8 = SHIFT_DIREITO | SOLTOU; // 0xB6

// Guarda o que o layout precisa lembrar entre um byte e outro: se o Shift
// está apertado. Quem usa cria a sua instância; não há variável global.
pub struct Interpretador {
    shift: bool,
}

impl Interpretador {
    pub const fn novo() -> Self {
        Interpretador { shift: false }
    }

    // Devolve o caractere da tecla, ou None se o byte não gera caractere
    // (Shift, tecla solta, tecla fora da tabela, como as setas).
    pub fn processar(&mut self, scancode: u8) -> Option<u8> {
        match scancode {
            SHIFT_ESQUERDO | SHIFT_DIREITO => {
                self.shift = true;
                None
            }
            SHIFT_ESQUERDO_SOLTO | SHIFT_DIREITO_SOLTO => {
                self.shift = false;
                None
            }
            c if c & SOLTOU != 0 => None,
            c => {
                let tabela = if self.shift { COM_SHIFT } else { NORMAL };
                tabela.get(c as usize).copied().filter(|&ch| ch != 0)
            }
        }
    }
}
