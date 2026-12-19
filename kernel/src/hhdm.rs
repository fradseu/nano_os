// HHDM (Higher Half Direct Map): com a paginação ligada, o kernel só enxerga
// endereços VIRTUAIS. Mas o pmm entrega páginas FÍSICAS, e as tabelas de
// página também guardam endereços físicos. O Limine resolve isso com um
// espelho: toda a RAM que interessa aparece também em "deslocamento + físico".
// Este módulo é a única porta entre os dois mundos.

use limine::request::HhdmRequest;

#[used]
#[unsafe(link_section = ".requests")]
static HHDM_REQUEST: HhdmRequest = HhdmRequest::new();

// Quanto somar a um endereço físico para enxergá-lo. None = o Limine não respondeu.
pub fn deslocamento() -> Option<u64> {
    HHDM_REQUEST.get_response().map(|resposta| resposta.offset())
}

// Só calcula o endereço, não lê nada (por isso não é unsafe). O espelho cobre
// RAM usável, memória do bootloader, o kernel e o framebuffer. Registradores
// de aparelhos (como o APIC) ficam de fora e terão que ser mapeados à parte.
pub fn ponteiro<T>(fisico: u64) -> Option<*mut T> {
    Some(deslocamento()?.checked_add(fisico)? as *mut T)
}
