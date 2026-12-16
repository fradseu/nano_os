# O kernel por dentro (estado no commit 87bb5ee)

1.281 linhas de Rust em 14 arquivos, `kernel/src/`. Sem crates além de `limine`.

## 1. Ordem de boot (`main.rs`, `_start`)

```
serial::init()                       "nano_os: kernel iniciado"
BASE_REVISION.is_supported()?        senão: avisa e para
memmap::print_memory_map()           mapa de memória do Limine
pmm::init()                          escolhe a maior região USABLE acima de 1 MiB
gdt::init()                          chama tss::init() antes; carrega GDT (CS 0x08, DS/SS 0x10, TSS 0x18) e ltr
idt::init()                          20 exceções + #DF na IST1 + IRQ 0/1 nos vetores 32/33; lidt
framebuffer::draw_rect(80,60,240,120, 0x003B82F6)   retângulo azul
pmm::alloc_pages(1)                  imprime o endereço da página
pic::init()                          remapeia para 32..47, tudo bloqueado
relogio::init()                      PIT a 100 Hz e pic::liberar(0)
teclado::init()                      esvazia o buffer do 8042 e pic::liberar(1)
idt::ligar_interrupcoes()            sti (sempre por ÚLTIMO)
loop { hlt; esvazia a fila do teclado → layout → linha → "[s.cc s] voce digitou: ..." }
```

`panic` imprime arquivo, linha e mensagem e para. `parar()` = `cli; hlt` em laço.

## 2. Mapa dos módulos

| Arquivo | Linhas | Faz | API pública |
|---|---|---|---|
| `main.rs` | 101 | Entrada, ordem de boot, laço principal, panic | `_start` |
| `serial.rs` | 60 | COM1 (0x3F8), 38400 baud | `init`, `write_byte`, `write_str`, `write_u64_hex`, `Serial` (impl `fmt::Write`) |
| `porta.rs` | 37 | Instruções `in`/`out` | `unsafe fn outb(porta,valor)`, `unsafe fn inb(porta)`, `unsafe fn esperar()` (out 0x80) |
| `memmap.rs` | 73 | Pedido e impressão do mapa de memória | `MEMORY_MAP_REQUEST`, `print_memory_map` |
| `pmm.rs` | 94 | Alocador bump de páginas de 4 KiB (não devolve) | `init`, `alloc_pages(n) -> Option<u64>` |
| `gdt.rs` | 100 | GDT de 5 entradas: nula, código 64, dados, TSS (16 bytes) | `init` |
| `tss.rs` | 88 | TSS de 104 bytes, pilha de emergência de 20 KiB | `IST_DOUBLE_FAULT = 1`, `init() -> u64` |
| `idt.rs` | 364 | IDT de 256 entradas, stubs naked, entrada comum, despachante | `init`, `ligar_interrupcoes` |
| `pic.rs` | 78 | PIC 8259 duplo | `VETOR_BASE = 32`, `init`, `liberar(irq)`, `fim_de_interrupcao(irq)` |
| `relogio.rs` | 50 | PIT canal 0 a 100 Hz, contador atômico | `TIQUES_POR_SEGUNDO = 100`, `init`, `tique`, `tiques` |
| `teclado.rs` | 87 | Driver PS/2: lê 0x60 na IRQ, fila SPSC de 64 bytes | `init`, `ao_receber_irq`, `ler_scancode` |
| `layout.rs` | 54 | Scancode set 1 → ASCII (US), estado do Shift | `Interpretador::novo()`, `processar(sc) -> Option<u8>` |
| `linha.rs` | 45 | Junta até 80 caracteres até o Enter; Backspace apaga | `Linha::nova()`, `receber(c) -> Option<&str>` |
| `framebuffer.rs` | 50 | Pedido do framebuffer e retângulo | `FRAMEBUFFER_REQUEST`, `draw_rect` |

Quem usa quem (as setas só descem): `main` → todos; `idt` → `pic`, `relogio`, `teclado`,
`tss`, `serial`; `gdt` → `tss`; `relogio`/`teclado`/`pic`/`serial` → `porta`.

## 3. Detalhes que costumam ser perguntados

### GDT (`gdt.rs`)
- Seletores: `KERNEL_CODE_SEL = 0x08`, `KERNEL_DATA_SEL = 0x10`, `TSS_SEL = 0x18`
  (seletor = índice × 8). Entradas 3 e 4 são a TSS (descritor de 16 bytes).
- Código: acesso `0x9A` (`1001_1010`), flag L=1. Dados: `0x92`. TSS: acesso `0x89`.
- Troca de CS: não existe `mov cs`; empilha seletor e endereço do rótulo `2:` e faz `retfq`.
- Mensagem: `gdt: carregada (CS=0x08, DS/SS=0x10, TSS=0x18)`.

### TSS (`tss.rs`)
- `#[repr(C, packed)]`: `reservado u32, rsp[3] u64, reservado u64, ist[7] u64,
  reservado u64, reservado u16, iomap_base u16` = 104 bytes (22 bytes reservados: 4+8+8+2).
- `const _: () = assert!(size_of::<Tss>() == 104);` falha a compilação se errar.
- Pilha `#[repr(C, align(16))] struct Pilha([u8; 4096*5])`; IST1 = topo (a pilha desce).
- Escreve a TSS inteira com `(&raw mut TSS).write(...)` (Rust 2024 proíbe `&mut` de `static mut`).
- Mensagem: `tss: pilha de emergencia IST1 de 0x... a 0x... (20 KiB)`.

### IDT (`idt.rs`)
- Entrada de 16 bytes `#[repr(C, packed)]`: endereço fatiado (16/16/32), seletor 0x08,
  `ist`, tipo `0x8E` (presente, anel 0, interrupt gate: desliga IF ao entrar).
- Exceções instaladas: 0–8, 10–14, 16–21 (20 no total; 9 e 15 ficam vazias).
  Com código de erro: 8, 10, 11, 12, 13, 14, 17, 21 (`stub_com_codigo!`); as outras
  empilham um 0 falso (`stub_sem_codigo!`). Cada stub empilha o vetor e pula para `entrada_comum`.
- `entrada_comum` (naked): salva rax, rcx, rdx, rsi, rdi, r8–r11; `mov rdi, rsp`; `cld`;
  `call tratar_interrupcao`; restaura; `add rsp, 16`; `iretq`. Pilha alinhada:
  40 (CPU) + 16 (código e vetor) + 72 (registradores) = 128.
- `Contexto` (`#[repr(C)]`): r11..rax, vetor, codigo_erro, rip, cs, rflags, rsp, ss.
- `tratar_interrupcao`: `match` do vetor (32 relógio, 33 teclado, cada um com EOI);
  vetor 3 (#BP, trap) imprime e volta; #DF imprime o RSP de agora (na IST1);
  #PF lê CR2 e decodifica bit 0 (proteção x não mapeada) e bit 1 (escrita x leitura);
  qualquer outro fault/abort imprime o diagnóstico e para (`cli; hlt`).
- Mensagem: `idt: carregada (20 excecoes da CPU, #DF na IST1, IRQs 0 e 1 nos vetores 32 e 33)`.

### PIC (`pic.rs`)
- Portas: mestre 0x20/0x21, escravo 0xA0/0xA1. ICW1 `0x11`, ICW2 32 e 40, ICW3 4 e 2,
  ICW4 `0x01`, com `esperar()` entre cada escrita.
- Começa com máscaras `0xFF/0xFF` (tudo bloqueado). `liberar(irq)` faz ler-mudar-escrever
  da máscara; para irq ≥ 8 libera também a IRQ 2 (cascata).
- EOI = `0x20` em 0x20 (e em 0xA0 se irq ≥ 8).
- Mensagem: `pic: IRQs remapeadas para os vetores 32..47 (todas bloqueadas)`.

### Relógio (`relogio.rs`)
- PIT 1.193.182 Hz, divisor 11931 (≈ 100,0 Hz), comando `0x36` em 0x43, divisor em 0x40 (baixo, alto).
- `static TIQUES: AtomicU64`; `tique()` = `fetch_add(1, Relaxed)`.
- Mensagem: `relogio: PIT a 100 Hz (divisor 11931)`.

### Teclado (`teclado.rs`, `layout.rs`, `linha.rs`)
- 8042: dados 0x60, status 0x64 (bit 0 = há byte). `init` lê e descarta enquanto status&1.
- Fila SPSC: `bytes: [AtomicU8; 64]`, `escrita`/`leitura: AtomicUsize` que só crescem
  (`wrapping_add`); cheia quando `escrita.wrapping_sub(leitura) == 64`; posição = `% 64`;
  `Release` ao publicar, `Acquire` ao ler. Cheia = perde o byte em silêncio (dívida anotada).
- Scancode set 1: soltar = código | 0x80. Shift esquerdo 0x2A/0xAA, direito 0x36/0xB6.
  Tabelas `NORMAL` e `COM_SHIFT` de tipo `&[u8; 58]`; 0 = sem caractere.
- `Linha`: 80 bytes, `\n` devolve o texto e zera, 0x08 apaga (`saturating_sub`), só ASCII imprimível entra.
- Setas/Ctrl/Alt ignorados (prefixo 0xE0 não tratado). Sem ç/acentos (ABNT2 seria outro layout).

### Memória
- Limine entrega o kernel no espaço alto (`0xffffffff8...`) com KASLR.
- `pmm`: maior região USABLE acima de 1 MiB; no QEMU padrão foi um pool de 31.981 páginas.
- Ainda não há: paginação própria, HHDM usado, heap, `alloc`. É a aula 6.

## 4. O que cada aula provou (resultados reais do raio-X)

| Aula | Experimento | Resultado |
|---|---|---|
| 3 (TSS) | Antes: estourar a pilha sem IST | `v=0e` → `v=08` com SP=0x700000000000, duas linhas `check_exception`, Triple fault |
| 3 | Depois: #DF na IST1 | Tratador rodou; `RSP agora=0xffffffffa463dbe0` dentro de 0x…a4638f30–0x…a463df30; sem triple fault |
| 3 | Boot normal | `int3` (trap) volta e o kernel segue |
| 4 (relógio) | Sem remapear o PIC | 1 interrupção no vetor 0x08: falso #DF com campos deslocados (RIP=0x8 era o CS; "código de erro" era o RIP; CS=0x286 era o RFLAGS com IF; RFLAGS era o RSP; RSP=0x10 era o SS), porque IRQ não empilha código de erro |
| 4 | Remapeado, sem EOI | Exatamente 1 interrupção no 0x20, nenhum segundo impresso |
| 4 | Jeito certo | 388 interrupções no 0x20 numa execução de `timeout 5` (o boot come o resto); imprimiu 1 s, 2 s, 3 s |
| 5 (teclado) | Antes (IRQ 1 bloqueada) | 0 no vetor 0x21; só o relógio contando |
| 5 | Sem ler 0x60 | 1 interrupção e silêncio (o 8042 espera alguém pegar o byte) |
| 5 | Scancodes crus | 28 interrupções, conta prévia 28: `0x2a 0x18 0x98 0xaa 0x26 0xa6 ...` |
| 5 | Jeito certo | `[4.54 s] voce digitou: Ola nano_os`, 28 interrupções |

As aulas 1 e 2 estão em `historico.md`.

## 5. Dívidas conhecidas (diga quando o assunto encostar nelas)

- `static mut` em `pmm`, `gdt`, `idt`, `tss` (sem trava; ok enquanto há 1 CPU e init antes do `sti`).
- `pmm` bump não devolve página (aula 6 troca por bitmap).
- PIC 8259 é legado; o caminho moderno é APIC/IOAPIC (adiado para o cap. 14 ou depois).
- Fila do teclado perde byte em silêncio quando cheia.
- README "O que ele já faz" parou na IDT v1: atualizar quando ele pedir ou numa etapa de arrumação (pergunte antes).
- Teclado só US; sem setas.
