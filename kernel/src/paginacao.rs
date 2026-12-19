// Memória virtual: todo endereço que o código usa passa por 4 tabelas antes de
// virar um endereço físico. Quem traduz é a CPU (a MMU), sozinha, a cada
// acesso; aqui a gente lê e edita as tabelas que ela consulta.
//
// Um endereço virtual é fatiado assim (9 + 9 + 9 + 9 + 12 = 48 bits):
//
//   47..39  linha da PML4   (nível 4)
//   38..30  linha da PDPT   (nível 3)
//   29..21  linha da PD     (nível 2)
//   20..12  linha da PT     (nível 1)
//   11..0   posição dentro da página de 4 KiB

use core::arch::asm;
use core::fmt::Write;

use crate::serial::Serial;
use crate::{hhdm, pmm};

pub const TAMANHO_PAGINA: u64 = 4096;

// Bits de uma entrada (Intel SDM, vol. 3, cap. 4).
pub const PRESENTE: u64 = 1 << 0;
pub const ESCRITA: u64 = 1 << 1;
pub const NAO_EXECUTA: u64 = 1 << 63;
// Na PDPT ou na PD, este bit diz "pare aqui: já é uma página grande" (1 GiB ou 2 MiB).
const PAGINA_GRANDE: u64 = 1 << 7;

// Os bits 12..51 da entrada guardam o endereço físico; o resto são bits de controle.
const MASCARA_ENDERECO: u64 = 0x000F_FFFF_FFFF_F000;
const ENTRADAS: usize = 512;

// 512 entradas de 8 bytes = exatamente uma página. O compilador confere.
#[repr(C, align(4096))]
struct Tabela([u64; ENTRADAS]);
const _: () = assert!(size_of::<Tabela>() == TAMANHO_PAGINA as usize);

const NOMES: [&str; 5] = ["", "PT", "PD", "PDPT", "PML4"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Erro {
    EnderecoInvalido, // não é canônico ou não começa numa página
    JaMapeado,        // trocar em silêncio esconderia um bug: desmapeie antes
    PaginaGrande,     // o caminho já termina numa página de 2 MiB ou 1 GiB
    NaoMapeado,
    SemMemoria,
    SemHhdm,
}

// Onde a caminhada terminou: a última entrada lida e em que nível ela estava.
struct Parada {
    nivel: usize,
    entrada: *mut u64,
    valor: u64,
}

// O CR3 guarda o endereço físico da PML4. É o "ponto de partida" da tradução.
fn ler_cr3() -> u64 {
    let cr3: u64;
    unsafe { asm!("mov {}, cr3", out(reg) cr3, options(nomem, nostack, preserves_flags)) };
    cr3 & MASCARA_ENDERECO
}

// A CPU guarda as traduções prontas numa memória rápida, a TLB. Ela NÃO percebe
// quando a gente edita a tabela: é preciso mandar esquecer aquela página.
fn invlpg(virt: u64) {
    unsafe { asm!("invlpg [{}]", in(reg) virt, options(nostack, preserves_flags)) };
}

// Com 48 bits úteis, os bits 48..63 têm que repetir o bit 47.
fn canonico(virt: u64) -> bool {
    ((virt << 16) as i64 >> 16) as u64 == virt
}

fn indice(virt: u64, nivel: usize) -> usize {
    (virt >> (12 + 9 * (nivel - 1))) as usize & (ENTRADAS - 1)
}

// Quantos bytes uma entrada final daquele nível cobre: 4 KiB, 2 MiB ou 1 GiB.
fn cobertura(nivel: usize) -> u64 {
    TAMANHO_PAGINA << (9 * (nivel - 1))
}

fn entrada(tabela: u64, virt: u64, nivel: usize) -> Result<*mut u64, Erro> {
    let t: *mut Tabela = hhdm::ponteiro(tabela).ok_or(Erro::SemHhdm)?;
    // O índice vai de 0 a 511: nunca sai da tabela.
    Ok(unsafe { (&raw mut (*t).0[indice(virt, nivel)]).cast::<u64>() })
}

// O mesmo passeio que a CPU faz: PML4 -> PDPT -> PD -> PT. Para quando falta
// uma tabela, quando acha página grande ou quando chega à PT. `ver` é chamado
// a cada andar, para quem quiser imprimir o caminho.
fn caminhar(virt: u64, mut ver: impl FnMut(usize, u64)) -> Result<Parada, Erro> {
    if !canonico(virt) {
        return Err(Erro::EnderecoInvalido);
    }
    let mut tabela = ler_cr3();
    let mut nivel = 4;
    loop {
        let entrada = entrada(tabela, virt, nivel)?;
        let valor = unsafe { entrada.read_volatile() };
        ver(nivel, valor);
        let acabou = nivel == 1 || valor & PRESENTE == 0 || valor & PAGINA_GRANDE != 0;
        if acabou {
            return Ok(Parada { nivel, entrada, valor });
        }
        tabela = valor & MASCARA_ENDERECO;
        nivel -= 1;
    }
}

// Virtual -> físico. None = não mapeado (usar esse endereço daria #PF).
pub fn traduzir(virt: u64) -> Option<u64> {
    let p = caminhar(virt, |_, _| {}).ok()?;
    if p.valor & PRESENTE == 0 {
        return None;
    }
    let dentro = cobertura(p.nivel) - 1;
    Some((p.valor & MASCARA_ENDERECO & !dentro) | (virt & dentro))
}

// Liga uma página virtual a uma física. Cria, com páginas do pmm, as tabelas
// que faltarem no caminho.
pub fn mapear(virt: u64, fis: u64, flags: u64) -> Result<(), Erro> {
    if !virt.is_multiple_of(TAMANHO_PAGINA) || fis & !MASCARA_ENDERECO != 0 {
        return Err(Erro::EnderecoInvalido);
    }
    loop {
        let p = caminhar(virt, |_, _| {})?;
        if p.valor & PRESENTE != 0 {
            return Err(if p.nivel == 1 { Erro::JaMapeado } else { Erro::PaginaGrande });
        }
        if p.nivel == 1 {
            // "Não presente" nunca entra na TLB, então aqui não precisa de invlpg.
            unsafe { p.entrada.write_volatile(fis | flags | PRESENTE) };
            return Ok(());
        }
        // Falta uma tabela. Ela nasce ZERADA antes de ser ligada: lixo aqui
        // seria lido pela CPU como se fossem mapeamentos de verdade.
        let nova = pmm::alloc_pages(1).ok_or(Erro::SemMemoria)?;
        let t: *mut Tabela = hhdm::ponteiro(nova).ok_or(Erro::SemHhdm)?;
        unsafe {
            t.write_bytes(0, 1);
            // Andar de cima liberado; quem restringe é a entrada final (a CPU
            // só deixa escrever se TODOS os níveis deixarem).
            p.entrada.write_volatile(nova | PRESENTE | ESCRITA);
        }
        // Repete a caminhada: agora ela desce pelo menos um andar a mais.
    }
}

// Desfaz o mapeamento e devolve a página física, que continua com o dono dela.
pub fn desmapear(virt: u64) -> Result<u64, Erro> {
    let p = caminhar(virt, |_, _| {})?;
    if p.valor & PRESENTE == 0 {
        return Err(Erro::NaoMapeado);
    }
    if p.nivel != 1 {
        return Err(Erro::PaginaGrande);
    }
    unsafe { p.entrada.write_volatile(0) };
    invlpg(virt);
    Ok(p.valor & MASCARA_ENDERECO)
}

// Diagnóstico: imprime cada andar do caminho, com a linha e o conteúdo.
pub fn mostrar_caminho(virt: u64) {
    let _ = writeln!(Serial, "caminho de {virt:#x}:");
    let _ = caminhar(virt, |nivel, valor| {
        let _ = writeln!(
            Serial,
            "  {:<4} linha {:>3} -> {valor:#x}{}",
            NOMES[nivel],
            indice(virt, nivel),
            if valor & PRESENTE == 0 {
                " (vazia)"
            } else if nivel > 1 && valor & PAGINA_GRANDE != 0 {
                " (pagina grande)"
            } else {
                ""
            }
        );
    });
    match traduzir(virt) {
        Some(fis) => writeln!(Serial, "  fisico = {fis:#x}"),
        None => writeln!(Serial, "  fisico = nenhum (nao mapeado)"),
    }
    .ok();
}

pub fn init() {
    let Some(desloc) = hhdm::deslocamento() else {
        let _ = writeln!(Serial, "paginacao: sem HHDM do Limine");
        return;
    };
    let _ = writeln!(Serial, "paginacao: CR3={:#x}, HHDM em {desloc:#x}", ler_cr3());
}
