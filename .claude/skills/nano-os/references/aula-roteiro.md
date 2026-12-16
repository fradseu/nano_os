# Como dar uma aula do nano_os, do "Bora, aula N" ao "Pode publicar"

Este é o roteiro que as aulas 3, 4 e 5 seguiram e que o Felipe aprovou. Siga na ordem.
Cada passo tem o "pronto quando".

## 0. Ao receber "Bora, aula N, <assunto>"

- A aula é a próxima do roteiro (seção 8). O assunto vem do roteiro, não invente outro.
- Abra a lista de tarefas com estes 7 passos (são os que as aulas 4 e 5 usaram):
  1. Copiar os arquivos do repositório para a pasta da aula
  2. Escrever os módulos novos
  3. Ajustar os módulos existentes
  4. Rodar os experimentos no laboratório com o raio-X
  5. Gerar os prints
  6. Escrever o capítulo no livreto
  7. Commitar no Codespace (sem push)
- Primeira mensagem: 1–3 frases dizendo o que a aula vai construir e o que ele vai ver
  acontecer. Nada de palestra antes de começar: ele aprende vendo o trabalho.

## 1. Copiar e entender o ponto de partida

- Copie do Codespace os arquivos que vão mudar para `C:\Estudos\Nano_os\aulaN\`
  (no desktop) ou trabalhe no clone (na nuvem).
- Leia os arquivos inteiros que vai mexer. Confira `git log --oneline -3` e `git status --short`
  (tem que estar limpo; se não estiver, pergunte antes de misturar).

Pronto quando: você sabe a ordem de inicialização atual do `main.rs` e onde a peça nova encaixa.

## 2. Escrever o código

Estilo do código do nano_os (o Felipe lê tudo, então é material didático):

- **Nomes em português**, sem acento em identificadores: `tratar_interrupcao`, `fim_de_interrupcao`,
  `ligar_interrupcoes`, `ao_receber_irq`, `ler_scancode`, `PORTA_DADOS`, `TIQUES_POR_SEGUNDO`.
  (Módulos antigos da Parte I estão em inglês: `serial::write_str`, `pmm::alloc_pages`,
  `framebuffer::draw_rect`. Não renomeie sem motivo; se renomear, explique no capítulo.)
- **Comentários em português**, explicando o PORQUÊ em linguagem de aula, com acento
  nos comentários dos módulos novos. Mensagens na serial SEM acento (`"relogio: PIT a 100 Hz"`):
  a serial/terminal não garante UTF-8.
- Formato das mensagens na serial: `modulo: o que aconteceu`, minúsculo
  (`pic: IRQs remapeadas para os vetores 32..47 (todas bloqueadas)`).
- Um módulo por responsabilidade (`teclado.rs` lê bytes, `layout.rs` traduz, `linha.rs` monta texto).
- Constantes com nome para todo número mágico (`const PORTA_DADOS: u16 = 0x60;`).
- `unsafe` só onde o hardware obriga, no menor bloco possível, com comentário dizendo o que você garante.
- Estado compartilhado com interrupção: atômicos (`AtomicU64`, `AtomicU8`, `AtomicUsize`), não `static mut`.
- Tratador de interrupção mínimo: lê o hardware, guarda, manda EOI, volta. O resto vai para o laço do `main`.
- Quebra o padrão de outra aula? Explique no capítulo, não esconda.

Antes de compilar, mostre ao Felipe em 2–3 frases o que mudou e por quê (ele acompanha).

## 3. Compilar e revisar

```bash
cargo build --manifest-path kernel/Cargo.toml 2>&1 | grep -E "^(warning|error)" -A8
cargo clippy --manifest-path kernel/Cargo.toml 2>&1 | grep -E "^(warning|error)" -A6
git status --short
```

Pronto quando: compila e o clippy só mostra o `identity_op` do `serial.rs` (proposital).
Aviso novo se resolve no código, não se silencia com `#[allow]` sem explicar.
Ex. real: `irq_00 as usize as u64` deu `function_casts_as_integer`; a correção foi
`let relogio: extern "C" fn() = irq_00;` e então `relogio as usize as u64`.

## 4. Os experimentos (o coração da aula)

Formato que o Felipe pediu: **antes e depois**, ao vivo numa aba do terminal, com o raio-X.

Desenho dos experimentos:

1. **Antes**: o código do último commit, mostrando que a coisa nova ainda não existe.
2. **Um ou dois jeitos de errar**: a variante quebrada que mostra POR QUE cada peça
   existe (sem remapear o PIC; sem EOI; sem ler a porta 0x60; sem IST...).
3. **(Opcional) os dados crus**: uma linha de laboratório que imprime o que o hardware
   manda (ex.: `lab: scancode 0x2a`).
4. **O jeito certo**.

**Faça a conta antes de rodar** e escreva-a (no chat e no livreto). Ex. da aula 5:
12 teclas, cada uma gera apertar+soltar, duas com Shift somam +2 cada → 28 interrupções.
Quando o raio-X bate com a conta, diga. Quando não bate, investigue antes de seguir;
nunca ajuste a conta depois para casar com o resultado.

Modelo de script (`aulaN/experimentos.sh`, sobe para `/tmp/aulaN.sh`):

```bash
#!/usr/bin/env bash
# Aula N: <assunto>. Roda num laboratório (/tmp/labN), sem tocar no repositório.
set -e
export PATH=$HOME/.cargo/bin:$PATH
REPO=/workspaces/nano_os
LAB=/tmp/labN
SAIDA=/tmp/aulaN_saida.txt
: > "$SAIDA"

# $1 = título, $2 = variante
rodar() {
    rm -rf "$LAB" && mkdir -p "$LAB" && cd "$LAB"
    cp -r "$REPO/kernel" "$REPO/limine" "$REPO/limine.conf" "$REPO/.cargo" "$LAB/"
    rm -rf kernel/target
    case "$2" in
        antes)   for f in main.rs idt.rs; do git -C "$REPO" show "HEAD:kernel/src/$f" > "kernel/src/$f"; done ;;
        quebrado) sed -i '/linha que faz a coisa certa/d' kernel/src/modulo.rs ;;
    esac
    cargo build -q --manifest-path kernel/Cargo.toml 2>&1 | grep -E '^error' -A8 || true

    mkdir -p iso/boot
    cp kernel/target/x86_64-unknown-none/debug/kernel iso/boot/kernel
    cp limine/limine-bios.sys limine/limine-bios-cd.bin limine/limine-uefi-cd.bin limine.conf iso/boot/
    xorriso -as mkisofs -b boot/limine-bios-cd.bin -no-emul-boot -boot-load-size 4 -boot-info-table \
        --efi-boot boot/limine-uefi-cd.bin -efi-boot-part --efi-boot-image --protective-msdos-label \
        iso -o lab.iso >/dev/null 2>&1
    ./limine/limine bios-install lab.iso >/dev/null 2>&1

    timeout 5 qemu-system-x86_64 -cdrom lab.iso -serial file:serial.log -display none \
        -no-reboot -d int -D int.log 2>/dev/null || true

    {
        echo
        echo "================ $1"
        grep -vE '^  base=|^memmap|^pmm|^fb:|^tss|^gdt|^nano_os|^idt' serial.log
        n=$(grep -A1 'Servicing hardware INT=0x21' int.log | grep -c 'IP=0008:ffffffff' || true)
        echo "  [raio-X] interrupcoes do <aparelho> (vetor 0x21) com o kernel rodando: $n"
    } | tee -a "$SAIDA"
}

rodar "1) ANTES (aula N-1): ..." antes
rodar "2) ... sem <peça>" quebrado
rodar "3) O jeito certo" certo
```

Detalhes que já morderam:

- `grep -c` devolve código 1 quando conta 0: sempre `|| true` dentro de `$( )` com `set -e`.
- O título de cada bloco começa com `================`: é por ele que os prints são separados.
- Filtre do `serial.log` as linhas repetidas de todo boot (memmap, pmm, gdt...) para o print ficar curto.
- Na aula 3, o experimento 1 uma vez saiu "grep: serial.log: No such file" (o QEMU não
  subiu). Rodar de novo (inteiro) resolveu. Se acontecer, diga que foi falha do
  laboratório e rode de novo; não esconda.
- Teclas: `sendkey` pelo `-monitor stdio` (ver `ambiente.md`, seção 5).

Contar outras coisas no raio-X (sempre com o filtro do kernel, `IP=0008:ffffffff` na
linha seguinte ou na mesma linha do `v=`):

```bash
grep -E ' v=0e ' int.log | grep -c 'IP=0008:ffffffff' || true    # page faults (#PF) do kernel
grep -E ' v=08 ' int.log | grep -c 'IP=0008:ffffffff' || true    # double faults
grep -c 'Triple fault' int.log || true
grep -E 'check_exception' int.log                                # cascatas
```

**Quando o raio-X não bate com a conta** (causas já vistas ou prováveis, nessa ordem):

1. O filtro do `grep`: contou interrupções do firmware/Limine (sem o filtro) ou cortou
   as do kernel (filtro errado). Rode sem filtro e compare.
2. Tempo: o `sleep` antes do `sendkey` curto demais (tecla chegou antes do `init`, que
   descarta o byte) ou o `timeout` curto (o QEMU morreu antes do fim).
3. O QEMU não subiu (`serial.log` vazio ou inexistente): falha de laboratório. Rode o script inteiro de novo.
4. A variante do `sed` não aplicou (o padrão não casou): confira com `grep` no arquivo do laboratório.
5. Só então, o kernel. Explique ao Felipe o que era, com o número real das execuções.

Mostre ao vivo: no desktop, uma aba do painel Terminal (`ambiente-windows.md`, seção 4).
Na nuvem, rode no terminal da sessão e cole o resumo.

Pronto quando: todos os experimentos rodaram, os números estão anotados e batem com a conta.

## 5. Prints

Um PNG por experimento (`aulaN_NN_nome.png`), gerado pelo `gerar_print.ps1`
(desktop). Confira 1–2 com Read. Mande o mais didático ao Felipe com SendUserFile.
Na nuvem, sem o script: use a saída em texto no livreto (bloco de código) e diga que
os prints ficam para quando houver a máquina dele.

## 6. O capítulo

Ver `livreto.md`. Esqueleto com `pending` → preencher seção por seção → desenho →
prints → glossário → Caderno. Contagem de linhas e números conferidos.

Avise o Felipe com uma linha quando começar o livreto ("Estou escrevendo o capítulo
13 no livreto: abertura, peças e código já foram; agora os experimentos"), porque
essa parte demora e ele está olhando.

## 7. Commit e a pergunta final

```bash
git add kernel/src && git commit -q -F - <<EOF
<Assunto>: <o que mudou>

- arquivo.rs: o que faz
- ...

Co-Authored-By: Claude <modelo> <noreply@anthropic.com>
EOF
git log --oneline -3
```

A partir do Windows, o heredoc vai inteiro dentro das aspas simples do `ssh` (foi
assim na aula 5 e funcionou):

```powershell
ssh nano-os 'cd /workspaces/nano_os && git add kernel/src && git -c core.editor=true commit -q -F - <<EOF && git log --oneline -3 && git status --short
Assunto: o que mudou

- arquivo.rs: o que faz

Co-Authored-By: Claude <modelo> <noreply@anthropic.com>
EOF'
```

- Não use aspas simples dentro da mensagem (fecham o comando). Título e corpo sem
  acento, como nos commits anteriores (a mensagem passa por terminais diferentes).
- O commit NÃO precisa de `bash -lc`: a identidade do git (autor = Felipe) já está
  configurada no Codespace. Só o push precisa do shell de login.

Não dê push. Termine com a mensagem final no formato da seção 4 de `felipe.md`,
com a pergunta "Publico o commit <hash> no GitHub?" sozinha no último parágrafo.

Quando ele responder "Pode publicar": push (desktop: `bash -lc` pelo SSH), confira no
GitHub, responda em 2–3 linhas com o hash publicado. Só isso.

## 8. O roteiro das aulas

| Aula | Capítulo | Assunto | Situação |
|---|---|---|---|
| etapa 0 | 8 | Arrumar o repositório (README, .gitignore, run.sh com RAIOX) | feita (e5bcbb8) |
| 1 | 9 | IDT com tratador do breakpoint (`int3`) | feita (7098a5e) |
| 2 | 10 | IDT v2: tratadores das 20 exceções (trap, fault, abort) | feita (3a1fc90) |
| 3 | 11 | TSS e IST1: pilha de emergência para o #DF | feita (d6d3238) |
| 4 | 12 | Relógio: PIC remapeado + PIT a 100 Hz (IRQ 0) | feita (d5f9a07) |
| 5 | 13 | Teclado: IRQ 1, fila circular, layout US, linha | feita (87bb5ee, push pendente) |
| 6 | 14 | Memória virtual: HHDM, alocador com bitmap, tabelas de página, página de guarda; APIC fica aqui ou depois | próxima |
| 7 | 15 | Heap: `Box`, `Vec`, `String` no kernel (`#[global_allocator]`) | futura |
| 8 | 16 | Texto na tela: console no framebuffer, fonte e rolagem | futura |
| depois | — | Multitarefa, espaço de usuário, sistema de arquivos, shell (README) | futuro |

Ideias para a aula 6 já prometidas no livreto: página de guarda abaixo da pilha
(cap. 11 explicou o conceito), trocar o `pmm` bump por bitmap que devolve página,
mapear/desmapear e provocar #PF de propósito com o raio-X mostrando `CR2`.

### O que se sabe hoje para a aula 6 (confira antes de afirmar ao Felipe)

| Pergunta | Estado |
|---|---|
| Revisão do protocolo | `BaseRevision::new()` do crate `limine 0.5.0` pede a **revisão 3** (a mais nova do crate) |
| HHDM | **Ainda não é pedido**: não existe `HhdmRequest` no código. A aula 6 cria o pedido (crate: `limine::request::HhdmRequest`) |
| O que o Limine já mapeou | O kernel roda em 4 níveis de paginação que o Limine montou (o CR3 aponta para elas). Na revisão 3, o Limine não promete mapa de identidade da memória baixa: leia o `PROTOCOL.md` do Limine 8.x e meça (leia o CR3 e ande nas tabelas) antes de afirmar |
| Pilha do kernel | É a que o Limine entrega (o protocolo fala em pelo menos 64 KiB; confira no `PROTOCOL.md`). A pilha de emergência IST1 é nossa, 20 KiB em `tss.rs` |
| Alocador | `pmm` bump, pool de 31.981 páginas no QEMU padrão, primeira página 0x100000 |
| APIC antes ou depois? | **Depois da paginação.** O APIC (local e IOAPIC) se programa por MMIO, em endereços físicos altos (o local APIC fica em 0xFEE00000 por padrão) que precisam estar mapeados. Sem a aula 6 não há como mapeá-los com segurança. Por isso o PIC 8259 ficou até aqui |
| Crate de referência | `x86_64` (tipos `PageTable`, `OffsetPageTable`) para a seção "Num projeto de verdade"; o nano_os escreve o seu, para aprender |

Medir antes de afirmar vale aqui mais do que em qualquer aula: memória virtual tem
muitas regras que mudam com a revisão do protocolo e com o modelo de CPU do QEMU.
