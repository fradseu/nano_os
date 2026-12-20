# nano_os

Meu sistema operacional, escrito do zero em Rust para aprender como um
computador funciona por baixo.

> Moderno não é abusivo. Moderno é eficiência. Tamanho não significa insignificância.

## O que ele já faz

- Boot pelo [Limine](https://github.com/limine-bootloader/limine) (BIOS e UEFI), em x86_64.
- Escreve na porta serial (COM1): é por onde o kernel "fala" durante o desenvolvimento.
- Lê o mapa de memória que o Limine entrega e mostra quanta RAM é utilizável.
- Aloca páginas físicas de 4 KiB (alocador "bump", ainda sem liberar).
- Carrega a própria GDT (segmentos de código e dados de 64 bits).
- Carrega a IDT e trata a exceção de breakpoint (`int3`).
- Desenha no framebuffer (um retângulo azul).
- Em caso de `panic`, mostra o arquivo, a linha e a mensagem.

## Como rodar

Precisa de: Rust estável com o alvo `x86_64-unknown-none`, `xorriso` e `qemu-system-x86_64`.
O Codespace do repositório já vem com tudo.

```bash
git clone --recurse-submodules https://github.com/fradseu/nano_os.git
cd nano_os
rustup target add x86_64-unknown-none
make -C limine            # compila o utilitário ./limine/limine (só na primeira vez)
./run.sh
```

A saída do kernel aparece no terminal (porta serial). Para ver também cada
interrupção e exceção que a CPU disparou:

```bash
RAIOX=1 ./run.sh          # grava em qemu-int.log
```

Para ver a tela do nano_os (o framebuffer) no navegador, dentro do Codespace:

```bash
nano_os_start.run         # Ctrl+C desliga
```

A aba abre sozinha no terminal do VS Code. Se não abrir, o endereço completo
aparece no terminal, e abrir só a porta 6080 também leva à tela.

Ele usa também o `novnc` e o `websockify`. Para funcionar sem o `./`, um atalho
precisa estar no PATH (uma vez só):

```bash
ln -s "$PWD/nano_os_start.run" ~/.local/bin/
```

## Estrutura

| Arquivo | O que faz |
|---|---|
| `kernel/src/main.rs` | Ponto de entrada (`_start`), ordem de inicialização e `panic` |
| `kernel/src/serial.rs` | Porta serial COM1 |
| `kernel/src/memmap.rs` | Mapa de memória do Limine |
| `kernel/src/pmm.rs` | Alocador de páginas físicas |
| `kernel/src/gdt.rs` | Tabela de segmentos (GDT) |
| `kernel/src/idt.rs` | Tabela de interrupções (IDT) e tratadores |
| `kernel/src/framebuffer.rs` | Desenho direto na memória de vídeo |
| `limine.conf` | Configuração do bootloader |
| `run.sh` | Compila, monta a ISO e roda no QEMU |
| `nano_os_start.run` | Chama o `run.sh` e mostra a tela no navegador |

## Próximos passos

1. Tratadores para as outras exceções (#DE, #UD, #DF, #GP, #PF) e TSS com pilha própria para o double fault.
2. Memória virtual: HHDM, alocador com bitmap, paginação e heap do kernel.
3. Timer (APIC), teclado e console de texto na tela.
4. Multitarefa, espaço de usuário, sistema de arquivos e shell.
