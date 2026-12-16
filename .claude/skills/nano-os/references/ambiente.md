# Ambiente: onde o nano_os compila, roda e é versionado

Leia antes do primeiro comando da sessão. Tudo aqui foi testado de verdade nas
aulas 1 a 5; o que não funcionou está marcado como "NÃO".

## 1. As três máquinas

| Máquina | O que é | Para que serve |
|---|---|---|
| Codespace `potential-barnacle-67qp59v74x35jjj` | Linux na nuvem do GitHub, pasta `/workspaces/nano_os` | Compila, roda o QEMU, faz commit e push. É a fonte da verdade do código |
| O computador do Felipe (Windows 11) | Onde o Claude desktop roda | Guarda cópias de trabalho por aula, gera os prints, fala com o Codespace por SSH. Detalhes em `ambiente-windows.md` (só existe na cópia local da skill) |
| Sessão na nuvem (claude.ai/code, projeto Nano_os) | Sandbox Linux do Claude | Clona o repositório e trabalha nele direto, sem o Codespace (seção 6) |

Repositório: `https://github.com/fradseu/nano_os` (público, branch `main`, submódulo `limine`).

## 2. Ferramentas (versões que estão no Codespace)

| Ferramenta | Versão | Observação |
|---|---|---|
| rustc / cargo | 1.100.0 estável | `~/.cargo/bin`. Em shell não interativo, faça `export PATH=$HOME/.cargo/bin:$PATH` |
| alvo | `x86_64-unknown-none` | definido em `.cargo/config.toml` (`[build] target = ...`) |
| edição | 2024 | `kernel/Cargo.toml`; `panic = "abort"` em dev e release; `[[bin]] test = false, bench = false` |
| crate | `limine = "0.5"` | `BaseRevision`, `MemoryMapRequest`, `FramebufferRequest` |
| Limine | 8.7 (submódulo em `limine/`) | `make -C limine` uma vez num clone novo, para gerar o utilitário `./limine/limine` |
| QEMU | 8.2.2 | `qemu-system-x86_64` |
| xorriso | 1.5.6 | monta a ISO |

Nightly NÃO é usado. Nada de `#![feature]`. O projeto é Rust estável de propósito.
Por isso não existe `extern "x86-interrupt"` (dá `error[E0658]`): os tratadores são
stubs `#[unsafe(naked)]` com `core::arch::naked_asm!`.

Manhas do Codespace:

- Ele **dorme sozinho depois de ~30 minutos parado**. O primeiro `ssh` o acorda e
  demora 30–60 s; não é erro, espere.
- O rust-analyzer do editor compila em segundo plano, então `cargo build` às vezes
  termina em 0,1 s sem mostrar aviso nenhum. Para ver os avisos de verdade, force:
  `touch kernel/src/main.rs` antes do `cargo build`/`cargo clippy`.
- O Limine é binário pronto (submódulo na branch `v8.x-binary`); não há linker script no repositório.

## 3. Compilar e rodar

```bash
cd /workspaces/nano_os
cargo build --manifest-path kernel/Cargo.toml        # só compila
cargo clippy --manifest-path kernel/Cargo.toml       # revisor; deve sair só 1 aviso (ver abaixo)
./run.sh                                             # compila, monta nano_os.iso e roda no QEMU (saída serial no terminal)
RAIOX=1 ./run.sh                                     # idem, e grava cada interrupção em qemu-int.log
```

O `run.sh` faz: `cargo build` → `rm -rf iso_root` → copia `kernel` + `limine-bios.sys`,
`limine-bios-cd.bin`, `limine-uefi-cd.bin`, `limine.conf` para `iso_root/boot/` →
`xorriso -as mkisofs ...` → `./limine/limine bios-install nano_os.iso` →
`qemu-system-x86_64 -cdrom nano_os.iso -serial stdio -display none -no-reboot`.

- `-no-reboot`: num triple fault o QEMU para, em vez de reiniciar em loop e esconder o erro.
- `-display none`: sem janela. O framebuffer (retângulo azul) só aparece se tirar isso ou usar `-vnc`.
- O kernel roda para sempre (laço com `hlt`). Para experimentos, sempre `timeout N`.

**Aviso de clippy que é esperado e fica:** `identity_op` em `serial.rs` (`0x3F8 + 0`).
É proposital: deixa claro que é o registrador 0 a partir da base. Qualquer OUTRO aviso
é novo e tem que ser resolvido antes do commit.

## 4. O raio-X (`-d int`)

É o log do QEMU com cada interrupção e exceção que a CPU disparou, mesmo quando o
kernel não imprime nada. É a ferramenta principal das aulas.

```bash
qemu-system-x86_64 -cdrom lab.iso -serial file:serial.log -display none -no-reboot \
    -d int -D int.log
```

Com `-d int`, mande a serial para arquivo (`-serial file:serial.log`) e leia depois.
Com `-serial stdio` junto do `-d int`, a saída fica lenta ou não aparece na aba.
O `run.sh` usa `-d int,cpu_reset` (mostra também o reset do triple fault).

Foto da tela (framebuffer), quando precisar mostrar o retângulo ou, no futuro, o console:

```bash
qemu-system-x86_64 -cdrom lab.iso -serial file:serial.log -monitor tcp:127.0.0.1:4444,server,nowait &
sleep 4; exec 3<>/dev/tcp/127.0.0.1/4444
printf "screendump /tmp/tela.png -f png\n" >&3; sleep 1; printf "quit\n" >&3
```

Como ler:

| Linha no `int.log` | Significado |
|---|---|
| `check_exception old: 0xe new 0xe` | Erro dentro do tratamento de outro erro: vai virar #DF |
| `check_exception old: 0x8 new 0xe` | Erro dentro do #DF: triple fault |
| `Triple fault` | A CPU desistiu (com `-no-reboot`, o QEMU para) |
| `v=0e e=0002 ... CR2=...` | Exceção 14 (#PF), código de erro e o endereço que faltou |
| `Servicing hardware INT=0x20` | Interrupção de hardware no vetor 32 (relógio) |
| `Servicing hardware INT=0x21` | Vetor 33 (teclado) |

O firmware (SeaBIOS) e o Limine também geram interrupções antes do kernel. Para contar
só as do kernel, filtre pelo RIP no espaço alto (o kernel mora em `0xffffffff8...`):

```bash
grep -A1 'Servicing hardware INT=0x21' int.log | grep -c 'IP=0008:ffffffff'
```

O kernel tem KASLR (o Limine sorteia o endereço virtual a cada boot), então endereços
como `0xffffffffa463dbe0` mudam de uma execução para outra. Compare faixas, não números.

## 5. O laboratório (`/tmp/labN`)

Experimento que quebra o kernel de propósito NUNCA mexe em `/workspaces/nano_os`.
Padrão usado desde a aula 3 (exemplo completo em `aula-roteiro.md`, seção 4):

1. `rm -rf /tmp/labN && mkdir -p /tmp/labN`, copia `kernel`, `limine`, `limine.conf`, `.cargo`; apaga `kernel/target`.
2. Aplica a variante com `sed` ou heredoc (ex.: apagar a linha que lê a porta `0x60`).
3. `cargo build -q`, monta a ISO igual ao `run.sh` (nome `lab.iso`).
4. `timeout N qemu-system-x86_64 ... -serial file:serial.log -d int -D int.log -no-reboot`.
5. Resume com `grep` e manda tudo para a tela E para `/tmp/aulaN_saida.txt` (`tee -a`).

A variante "antes" usa o código do último commit: `git -C /workspaces/nano_os show HEAD:kernel/src/arquivo.rs > kernel/src/arquivo.rs`.

### Digitar sozinho no QEMU (aula 5)

O monitor do QEMU aceita `sendkey`. Alimente o monitor pela entrada padrão:

```bash
digitar() { sleep 4; for t in shift-o l a spc n a n o shift-minus o s ret; do echo "sendkey $t"; sleep 0.15; done; sleep 1; echo quit; }
digitar | timeout 15 qemu-system-x86_64 -cdrom lab.iso -serial file:serial.log -display none \
    -no-reboot -d int -D int.log -monitor stdio >/dev/null 2>&1
```

O `sleep 4` espera o boot. Sem ele, as teclas chegam antes do kernel ligar a IRQ 1.

## 6. Trabalhando direto numa sessão na nuvem (sem Codespace)

Se você está numa sessão do claude.ai/code e não tem o Codespace:

```bash
git clone --recurse-submodules https://github.com/fradseu/nano_os.git && cd nano_os
curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal   # se não houver Rust
. "$HOME/.cargo/env"
rustup target add x86_64-unknown-none
sudo apt-get install -y qemu-system-x86 xorriso                   # se faltar e houver sudo
make -C limine
./run.sh
```

Se não der para instalar QEMU, diga isso ao Felipe em uma linha e faça o que der
(compilar e clippy). Nunca finja que rodou um experimento.

Na nuvem, o push segue a MESMA regra: commit sim, push só depois de "Pode publicar".
Se a sessão trabalha num branch próprio, diga o nome do branch e pergunte se abre PR
ou se vai direto para `main`.

Autenticação na nuvem: o push só funciona se o repositório `fradseu/nano_os` estiver
ligado ao projeto/sessão do claude.ai/code (é essa ligação que dá a credencial). Se o
`git push` pedir usuário ou senha, NÃO peça token ao Felipe: diga que o repositório
precisa ser ligado ao projeto (isso é ele quem faz, nas configurações do projeto no
claude.ai/code) e pare o push. Enquanto isso, o commit existe só naquela sessão da
nuvem e se perde se ela for descartada: salve um patch (`git format-patch -1 -o /tmp/`)
e mostre a ele, para ser aplicado no Codespace com `git am` se preciso. O projeto "Nano_os" foi criado em
2026-12-16 **sem repositório ligado**.

Conector Claude Docs na nuvem: confira na lista de ferramentas da sessão. Se não
houver, avise e deixe o capítulo para uma sessão que tenha (ver `livreto.md`, plano B).

Atenção: o Codespace e a sessão na nuvem são cópias diferentes. Antes de trabalhar
na nuvem, confira se o GitHub tem o último commit (commits só no Codespace, como o
`87bb5ee` enquanto não foi publicado, NÃO aparecem no clone da nuvem). Se faltar,
diga ao Felipe e não refaça a aula em cima de código velho.

## 7. Git

- Branch único: `main`. Sem PR até hoje: commit direto em `main` no Codespace.
- Mensagem: título curto em português, sem acento no título (os anteriores não têm),
  no formato `Assunto: o que mudou`, corpo com uma linha por arquivo/ideia e, no fim:
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` (use o modelo da sessão).
- Commits até agora (todos publicados, exceto o último):

| Hash | Título |
|---|---|
| f16e73b | Initial commit |
| 5bd6f43 | Primeiros códigos nano_os |
| e5bcbb8 | Etapa 0: arruma o repositorio |
| 7098a5e | IDT: tabela de interrupcoes com tratador do breakpoint (int3) |
| 3a1fc90 | IDT v2: tratadores para as 20 excecoes da CPU |
| d6d3238 | TSS: pilha de emergencia (IST1) para o double fault |
| d5f9a07 | Relogio: PIT a 100 Hz pela IRQ 0 do PIC |
| 87bb5ee | Teclado: IRQ 1, fila circular, layout US e linha com Enter (no Codespace, push pendente) |

- **Push só depois do Felipe dizer "Pode publicar"** (ou equivalente claro, como "publica").
  "Sim", "bora", "ok" sobre outra pergunta NÃO autorizam push. Depois do push, confira
  que o GitHub tem o commit (ver `ambiente-windows.md` ou `git ls-remote origin main`).
- `.gitignore` já ignora `kernel/target/`, `iso_root/`, `*.iso`, `*.log`.
- Clone novo precisa de `make -C limine` e o `run.sh` apaga `iso_root` a cada execução.
