# Histórico: como chegamos aqui (aulas 0 a 5) e o que ficou pendente

Use para responder "o que já fizemos?", para não repetir experimento e para manter
coerência com o que já foi ensinado. Aulas 3 a 5 em detalhe estão em `kernel.md`, seção 4.

## 1. Como a parceria começou (2026-12-15)

1. Ele perguntou como conectar o Codespace ao Claude. Foram oferecidos 3 caminhos
   (Claude Code dentro do Codespace, SSH pelo `gh`, plugin do GitHub). Ele escolheu: "Instala o gh".
2. A instalação geral do `gh` pediu admin (UAC). Ele cortou: "só pode instalar para mim
   mesmo nao pode ser geral "mobile" portable". Foi instalado em escopo de usuário (zip portátil).
3. **O login no GitHub ele fez sozinho** (o Claude nunca digita senha nem código de
   verificação). Depois foi criado o alias SSH `nano-os`.
4. Ele mandou um link de conversa do ChatGPT com muitas ideias. O Claude leu só o fim
   e ele perguntou: **"vc leu completamente o chat?"**. Resposta honesta ("Não. Fui
   conferir como li e encontrei dois buracos") e leitura completa. Lição: leia TUDO
   antes de resumir, e admita quando não leu.
5. Ele decidiu o foco: "a idéia é o kernel primeiro rsrs o resto foi momento de
   distração e happy hour mental".
6. Ele explicou como quer aprender: "eu amo fazer e ver acontecer, no caso vc vai me
   ensinar né e eu vou ver acontecer, quase como ler o livro e ver o professor fazer".
   E depois: "não consigo agora estou lendo e observando vc fazer para aprender".
   **Quem escreve o código é o Claude**; ele lê tudo e pergunta. (A ideia "você escreve,
   eu reviso" foi abandonada.)
7. A sessão nasceu na pasta do MeuHgg, onde uma trava de segundo fator bloqueou um
   `rm -rf` do laboratório. O Claude NÃO contornou a trava; explicou. Ele mudou a sessão
   para `C:\Estudos\Nano_os` ("mudei a pasta agora vc está livre kkkk"). Regra: nunca
   desligar, driblar ou "dar um jeito" em trava de segurança, mesmo com liberação dele.

## 2. O ponto de partida (commit 5bd6f43, 403 linhas, escritas por ele antes das aulas)

- `_start`: serial, mapa de memória, pmm, gdt, retângulo azul, `alloc_pages(1)`, laço `hlt`. Panic só dizia "PANIC!".
- Problemas que a etapa 0 resolveu: `[[bin]]` no arquivo errado (`.cargo/config.toml`, ignorado),
  127 arquivos de `kernel/target` versionados, Limine sem `.gitmodules`.
- QEMU: 16 regiões de memória, 125 MiB utilizáveis; kernel em 0x7df1000; framebuffer em
  0xfd000000 (1280x800, retângulo em x=80, y=60); pool do pmm 0x100000–0x7ded000 (31.981 páginas).
- GDT: nula, código `0x00209A0000000000` (0x08), dados `0x0000920000000000` (0x10); `lgdt` + `retfq`.
- Serial COM1 0x3F8 a 38400 baud, 8N1, `\r\n`.

## 3. Etapa 0 — Arrumando a casa (cap. 8, e5bcbb8)

`.gitignore`; `.gitmodules` do Limine (branch `v8.x-binary`); `[[bin]]` movido para
`kernel/Cargo.toml`; `BASE_REVISION.is_supported()` com `parar() -> !`; `struct Serial`
com `impl core::fmt::Write` (para `writeln!`); panic com arquivo, linha e mensagem
(`PANIC! panicked at src/main.rs:36:5: teste da aula: deu ruim de proposito`);
`run.sh` com `-no-reboot` e `RAIOX=1`; README em português com o lema.
Commits separados para contar a história (etapa 0 antes da IDT).

## 4. Aula 1 — A IDT (cap. 9, 7098a5e)

- Pedido: "Bora, IDT". Pergunta dele no meio: "igual o on error goto?" (sim; virou o título do capítulo).
- Experimento sem IDT: `int3` depois da GDT → raio-X `v=03` → `v=0d e=001a` → `v=08` →
  `Triple fault`. Leitura do código de erro: `0x1a = 0b11010`, bit 1 = "o problema é na
  IDT", `0x1a >> 3 = 3` = entrada 3.
- `extern "x86-interrupt"` não existe no Rust estável (`error[E0658]`): a solução foi
  stub `#[unsafe(naked)]` + `core::arch::naked_asm!`.
- Com IDT: `EXCECAO #BP (breakpoint) em RIP=0xffffffffbcf22a60` e `lab: sobrevivi ao int3!`.
  O raio-X mostrou o `int3` em ...a5f e o tratador recebeu ...a60: 1 byte depois, porque
  `int3` (0xCC) é trap.
- `a / 0` em Rust não gera #DE: o compilador põe uma checagem e chama panic.
- "não pode ter mais?" (mais de 256 tratadores): o vetor cabe em 1 byte; 0–31 são da CPU,
  sobram 224; as saídas são despachante (uma porta, vários ouvintes, "o seu Riverpod"),
  compartilhar a linha ("foi você?") e uma IDT por núcleo + MSI-X.
- Tabela VBA x CPU que ele gostou:

| VBA | CPU |
|---|---|
| `On Error GoTo Tratador` | `lidt` (registrar os tratadores) |
| `Err.Number` | número do vetor |
| `Resume Next` | `iretq` depois de um trap |
| `Resume` | `iretq` depois de um fault (tenta de novo) |
| `Worksheet_Change` | interrupção de hardware (evento de fora) |

## 5. Aula 2 — Trap, fault e abort (cap. 10, 3a1fc90)

- IDT v2 com `Contexto`, macros `stub_sem_codigo!`/`stub_com_codigo!`, `entrada_comum`, 20 exceções.
- 5 experimentos (`/tmp/aula2.sh`, `/tmp/lab2`):

| # | Experimento | Resultado |
|---|---|---|
| 1 | Tratador ingênuo que volta de um `ud2` | 2.855 exceções #UD em 3 s no mesmo RIP (uma 1ª medição deu 2.904) |
| 2 | "Jeitinho" `RIP += 2` | 1 exceção e `lab: sobrevivi ao ud2!`: funciona, mas é o `On Error Resume Next` que esconde o erro |
| 3 | `int3` e depois `ud2` | O RIP do #BP é igual ao RIP do #UD (trap aponta para a próxima; fault para a que falhou) |
| 4 | Divisão por zero com `div` de verdade (asm) | #DE, vetor 0 |
| 5 | `read_volatile` de 0x7000_0000_0000 | #PF, `CR2=0x700000000000`, "pagina nao mapeada (leitura)" |

- Analogia: receita de bolo (trap = marcador de página; fault = linha borrada, reler
  só adianta se alguém consertou; abort = o livro pegou fogo).
- Erro de laboratório que apareceu: o `sed` trocou a chamada mas não a mensagem, e a
  serial dizia "Parando a CPU" sem parar. Corrigido o `sed` e rodado de novo.
- Durante esta aula ele pediu os prints e o livreto (ver `livreto.md`).

## 6. Aulas 3, 4 e 5

Ver `kernel.md`, seção 4 (números) e seção 3 (como cada peça funciona). Resumo:
aula 3 = TSS/IST1 (cascata #PF → #DF → triple fault resolvida); aula 4 = PIC remapeado
+ PIT a 100 Hz (falso #DF sem remapear; 1 tique sem EOI; 388 com tudo certo);
aula 5 = teclado (0 / 1 / 28 / 28 interrupções; "Ola nano_os").

Entre a aula 3 e a 4 houve as "Perguntas do leitor" (C e u64) e as perguntas
paralelas sobre placas Orange Pi (ver `felipe.md`, seção 6).

## 7. Linha do tempo dos "Pode publicar"

| Quando ele disse | O que foi publicado |
|---|---|
| depois da aula 1 | e5bcbb8 (etapa 0) + 7098a5e (IDT) |
| depois da aula 2 | 3a1fc90 |
| depois da aula 3 | d6d3238 |
| depois da aula 4 | d5f9a07 |
| (ainda não) | 87bb5ee (teclado) |

## 8. Pendências abertas com o Felipe (pergunte só quando fizer sentido, uma de cada vez)

1. Push do `87bb5ee` (e de qualquer commit novo): só com "Pode publicar".
2. O doc errado "Livreto: builds mais rápidas no GitHub Actions" (`5ac2529e-98f5-4022-88b1-893bc3566109`):
   apagar? Só com confirmação explícita.
3. A aba vazia "Capítulos 1.. 2..." do livreto: o que ele quer nela?
4. Caderno de próximos capítulos do livreto desatualizado (ainda lista 11–13 como próximos): corrigir na próxima edição do livreto.
5. README "O que ele já faz" parou na IDT v1: propor atualizar junto de alguma aula (é commit, segue a regra do push).
6. Ele ganhou no GitHub um aviso de 90% dos minutos de Actions (dezembro de 2026), causado por
   outro repositório dele, não pelo nano_os (o nano_os é público e não tem workflow).
   Não mexa em repositório que não seja o nano_os.

## 9. Ideias estacionadas (não traga de volta sem ele pedir)

Da conversa com o ChatGPT: as outras ideias "Nano*" (NanoCalc, uma planilha com motor
de fórmulas em Rust; NanoSalário; NanoPrazo; PDCA do reajuste) ficaram "na gaveta da
happy hour". Ideias de kernel para muito depois: IPC por eventos no estilo Riverpod
(message passing, wait/wake), "porteiro" de capacidades no estilo seL4, padronização de
drivers. Metas da filosofia "moderno é eficiência": bootar em 32 MB de RAM (8 MB como
meta ousada), CPU < 2% parada, `hlt` quando ocioso. Ambição declarada: "Recriar o WinXP
hahhaha", com uso nano de memória.
