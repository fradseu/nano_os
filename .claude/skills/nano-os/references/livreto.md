# O Livreto do nano_os

O livreto é onde o Felipe estuda depois da aula. Cada aula vira um capítulo. É tão
entrega quanto o código: aula sem capítulo não terminou.

## 1. Onde ele está

| Item | Valor |
|---|---|
| Link | https://claude.ai/artifact/Ps93sk9BRYcSED2H59UPgU |
| Tipo | Doc do **Claude Docs** (conector "Claude Docs"). NÃO é artefato HTML |
| Container (project) | `{"kind":"project","id":"b9293322-4686-48b1-a4d2-716022f583c1"}` |
| Nó do documento (aba principal) | `7e81d226-a758`, engine `prose` |
| Arquivo da aba principal | `ead6cbae-742a` (é o `parent` de widgets novos) |
| Heading "Glossário" | `m623b10av0d.14621` (capítulos novos entram ANTES dele) |
| Tabela do glossário | `m623b10av0d.42510` |
| Heading "Caderno de hipóteses e próximos capítulos" | `m623b10av0d.16366`; a lista numerada é `m623b10av0d.17001` |

Os ids de bloco mudam quando o texto é reescrito. Antes de editar algo que não foi
você que acabou de criar, leia de novo (`read` com `{"kind":"search", ...}` ou
`{"kind":"view","outline":true}`) e use o id que voltar.

Regras do Felipe:

- Escreva **só pelo conector Claude Docs** (`batch`, `update`, `read`, `guide`). Nunca
  publique HTML, nunca crie arquivo local "no lugar" do livreto, nunca crie outro doc.
- O livreto é do nano_os. Uma vez foi criado por engano um "livreto de builds" (sobre
  GitHub Actions) e ele reagiu: "Mané tá criando livreso de builds ? É sobre o nano_os
  oooooooo deixa de loucura". Esse doc errado ainda existe: é o **artefato** de slug
  `5ac2529e-98f5-4022-88b1-893bc3566109`, título "Livreto: builds mais rápidas no GitHub
  Actions". Só apague quando ele pedir com todas as letras ("pode apagar o livreto de
  builds"). Como: confira o título com `get_artifact` (claude-artifacts), confira que NÃO
  é o `b9293322-...` do nano_os, e use `delete_artifact` do claude-artifacts com esse
  slug (o app pede a confirmação dele; não há como desfazer por aqui). Depois tire a
  pendência da skill (`historico.md`, seção 8).
- Existe uma aba vazia criada por ele, "Capítulos 1.. 2..." (arquivo `4e108662-97bc`,
  nó `ea9e4349-c0c3`). Não mexa até ele dizer o que quer com ela.
- O doc "aceita sugestões". Como foi criado nesta parceria e ele pediu os capítulos,
  as edições vão direto (sem modo sugestão), A NÃO SER que ele esteja no modo
  Sugestão ou peça para revisar o que já existe: aí, sugestão.

Se o conector Claude Docs não estiver disponível na sessão, diga isso em uma linha e
peça para ele ligar o conector. Não escreva o capítulo em outro lugar.

## 2. Como o livreto está organizado

```
# Livreto do nano_os                    (data + @Felipe)
## Como usar este livreto               (as 7 partes de um capítulo; a seção de arquitetura; onde os experimentos rodam)
## Parte I — Do zero absoluto           (as 403 linhas que existiam antes das aulas)
## Capítulo 0 — O que é um sistema operacional   (termina com "Arquitetura e boas práticas: como o código do nano_os se organiza")
## Capítulo 1 — Como um PC liga
## Capítulo 2 — Rust sem chão
## Capítulo 3 — O interfone: a porta serial
## Capítulo 4 — A planta do prédio: o mapa de memória
## Capítulo 5 — Distribuindo páginas: o alocador bump
## Capítulo 6 — O crachá: a GDT
## Capítulo 7 — Pintando a fachada: o framebuffer
## Parte II — As aulas
## Capítulo 8 — Arrumando a casa (etapa 0)
## Capítulo 9 — A IDT, o "On Error GoTo" da CPU               (aula 1)
## Capítulo 10 — Trap, fault e abort: Resume x Resume Next   (aula 2; termina com "### Perguntas do leitor")
## Capítulo 11 — TSS e a pilha de emergência                 (aula 3)
## Capítulo 12 — O relógio: o hardware bate na porta         (aula 4)
## Capítulo 13 — O teclado: a interrupção que traz recado     (aula 5)
## Glossário                            (tabela Termo | O que é, em poucas palavras | No prédio | Capítulo)
## Caderno de hipóteses e próximos capítulos
```

Regra de numeração: aula N = capítulo N + 8. A próxima aula (6) é o capítulo 14.

## 3. Molde de um capítulo de aula

O "Como usar este livreto" promete esta ordem (siga, adaptando títulos):

1. **A dúvida**: a pergunta que o Felipe fez, com as palavras dele (quando houver).
2. **A analogia**: o conceito com coisa do dia a dia (prédio, portaria, síndico...).
3. **O problema acontecendo**: experimento mostrando o defeito antes do conserto.
4. **O conceito**: como o hardware funciona de verdade.
5. **O código**: o trecho que resolve, com comentários.
6. **O porquê**: por que assim e não de outro jeito.
7. **O resultado**: o mesmo experimento funcionando.
8. Desde o cap. 11: **Arquitetura e boas práticas** (seção 4 abaixo).

Na prática os capítulos 11 a 13 ficaram assim (é o padrão atual, copie):

```
## Capítulo N — <Título>: <subtítulo com a analogia>
<Resultado da aula em 1 frase, com a saída real em `code`>
### A analogia: <nome>                       (parágrafos curtos; às vezes tabela "No prédio | No computador")
### As peças, uma por uma                    (negrito no início de cada peça; tabela quando houver bytes/bits)
### O código, arquivo por arquivo            (tabela Arquivo | Linhas | Responsabilidade; 2–4 trechos curtos de código)
### Os experimentos: <título>                (a conta ANTES de rodar; tabela Experimento | número | o que a serial mostra; um parágrafo + print por experimento)
### <Um desenho>                             (widget embutido com legenda, ver seção 6)
### Arquitetura e boas práticas              (seção 4)
Para conferir sozinho: lista de fontes oficiais
```

Contagens de linhas citadas no texto têm que bater com `wc -l` do arquivo commitado.
Números de experimento têm que ser os que saíram na execução real.

## 4. A seção "Arquitetura e boas práticas" (obrigatória do cap. 11 em diante)

É a parte mais importante para o Felipe (ver `felipe.md`, seção 3). Estrutura fixa:

1. Um parágrafo de abertura: o que um dev experiente faria aqui e por quê.
2. Tabela **Pergunta | O que fizemos | Nome do padrão | Por quê**, com as 7 perguntas dele
   (pode juntar ou pular uma que não se aplica, nunca inventar padrão para preencher):
   - Estrutura de pastas e arquivos
   - Onde colocar as regras (de negócio)
   - Separar responsabilidades
   - Quando usar cada padrão
   - Organizar componentes, serviços e controladores (no kernel: quem chama quem)
   - Código escalável / fácil de manter
   - Como saber se está no jeito recomendado
3. **O mesmo padrão no MeuHgg**: paralelo concreto com o projeto do trabalho dele
   (Go/Gin no backend, Angular no frontend, PostgreSQL). Ex.: camadas repository →
   service → handler; canal com buffer do Go como fila produtor/consumidor; injeção
   de `*sql.DB` no handler; serviço Angular com estado.
4. **O que ainda está fora do ideal (e por quê)**: o que foi simplificado de propósito
   e quando vai mudar. Honestidade aqui é regra: nunca vender o código como perfeito.
5. **Num projeto de verdade**: o crate/biblioteca que a comunidade usaria
   (`x86_64`, `pic8259`, `pc-keyboard`, `spin`, `linked_list_allocator`...).
6. **Para conferir sozinho**: links oficiais (OSDev Wiki, Intel SDM, doc.rust-lang.org,
   Rust API Guidelines, Effective Go, angular.dev). A regra "como saber se está certo"
   é sempre: confira na fonte, não confie em quem explica.

Padrões já ensinados (não repita como novidade; cite como "o mesmo do capítulo X"):

| Cap. | Padrões |
|---|---|
| 0 | Camadas (main → módulos → hardware), "as setas só descem", `static mut` global como dívida, `unsafe` encapsulado |
| 11 | Uma responsabilidade por módulo (`tss.rs`), checagem em tempo de compilação (`const _: () = assert!(size_of::<Tss>() == 104)`), `&raw mut` em vez de referência para `static mut` |
| 12 | Extrair módulo no segundo usuário (`porta.rs`), top half / bottom half (tratador mínimo), despachante, atômico em vez de `static mut`, renomear quando o nome mente (`tratar_excecao` → `tratar_interrupcao`), YAGNI, warnings como erro de verdade; APIC adiado para o cap. 14 |
| 9–10 | Fonte única da verdade (um só lugar define cada coisa), fail fast (parar mostrando o diagnóstico em vez de seguir quebrado), tornar a ordem errada impossível |
| 10 (Perguntas) | Contrato na fronteira (ABI do C, JSON entre Angular e Go), fronteira estreita e miolo limpo |
| 13 | Camadas driver → layout → linha, produtor/consumidor com fila SPSC, "regra perto do dado", aberto/fechado (cada driver chama `pic::liberar(n)`), estado explícito em vez de global, extrair a fila só no 2º usuário, deixar o compilador conferir (`[u8; 58]`), prever antes de medir, lógica pura testável |

## 5. Imagens (prints)

Duas ferramentas, nessa ordem, no mesmo turno:

1. `upload_asset` do conector **claude-artifacts** com `slug = b9293322-4686-48b1-a4d2-716022f583c1`
   e `files = [{name, path}]` (caminho local do PNG). Devolve um `opaque_id` por arquivo.
2. `batch` do Claude Docs com um `create` por imagem:
   `{"$lid":"b1","verb":"create","object":"blob","engine":"blob","payload":{"asset":"<opaque_id>"}}`.
   Devolve o id do blob (ex.: `58e4023d-837f`).
3. Insira no texto como markdown: `![texto alternativo](blob/<id do blob>)`, num
   `insert` com `side: "after"` do parágrafo do experimento.

Nome do arquivo: `aulaN_NN_nome_curto.png`. Um print por experimento.

## 6. Desenhos (widgets)

Um diagrama por capítulo, em SVG dentro de um widget, criado e embutido no mesmo `batch`:

```json
[{"$lid":"w","verb":"create","object":"node","engine":"widget",
  "payload":{"parent":{"object":"file","id":"ead6cbae-742a"},"code":"export default () => <svg ...>...</svg>;"}},
 {"verb":"update","ref":{"object":"node","id":"7e81d226-a758"},"engine":"prose",
  "payload":{"ops":[{"op":"replace","target":{"kind":"blocks","ids":["<id do pending>"]},
   "with":{"as":"markdown","blocks":{"dia":{"type":"embed","ref":"node/$lid:w","caption":"<legenda curta · ideia principal>"}},
   "from":{"kind":"inline","content":"### <título>\n\n<?claude block dia?>\n\n<parágrafo que explica o desenho>"}}}]}}]
```

- Cores só por variáveis: `var(--cds-chart-axis)`, `var(--cds-chart-grid)`,
  `var(--cds-chart-categorical-1)`, `var(--cds-text-primary)`, `var(--cds-text-secondary)`.
- Cada `<text>` com `data-claude-text-id`, cada grupo com `data-claude-anchor`.
- Título do desenho = a conclusão ("O tratador só guarda o byte; letra e linha são feitas fora da interrupção").
- Depois de criar, **olhe**: `read` do nó do widget com `{"kind":"screenshot"}`. Se o
  texto do parágrafo não bater com o que o desenho mostra, corrija o texto.
- Widgets existentes: cap. 0 `4e99c104-1ffb`, cap. 11 `a5f6320e-625c`, cap. 12 `9e87f54e-119a`, cap. 13 `6b93f3d2-3159`.

## 7. Receita de escrita com o conector (o que funcionou)

1. Leia `guide(["topic.index"])` se não tiver as instruções do conector no contexto.
2. **Plante o esqueleto primeiro**: um `insert` antes do Glossário com um bloco
   `pending` por seção (`{"type":"pending","intent":"..."}`), todos num `insert` só.
3. Preencha cada seção com `replace` do id do `pending` (`as: "markdown"`).
4. Ajuste fino com `replace` de `{"kind":"find","text":"trecho exato"}` e `as: "text"`.
5. Glossário: uma linha nova por termo, `insert` `side: "after"` da linha que vem antes
   em ordem alfabética, com `as: "blocks"` e o JSON da linha:
   `{"type":"row","content":[{"type":"cell","content":[{"type":"paragraph","content":[{"type":"text","text":"Termo"}]}]}, ...4 células...]}`.
   Código numa célula: `{"type":"text","text":"ltr","marks":[{"type":"code"}]}`.
   Depois leia a tabela (`{"kind":"view","parentId":"m623b10av0d.42510"}`) e confira a ordem.
6. Atualize o **Caderno** (lista `m623b10av0d.17001`): o capítulo da aula que acabou
   sai de "próximos" e o seguinte fica no topo. Até a aula 5 isso NÃO foi feito: a
   lista ainda mostra 11, 12 e 13, e o item 12 ainda fala em "APIC" (a aula 4 usou o
   PIC 8259; o APIC ficou para depois da paginação). Na próxima edição, troque a lista
   inteira com um `replace` do bloco `m623b10av0d.17001` (`as: "markdown"`, lista
   numerada nova com 14, 15, 16 e a nota do APIC).

**Antes da primeira edição de cada sessão**, leia `guide(["topic.index"])` do Claude
Docs, mesmo que você ache que sabe: o conector cobra isso e as regras dele podem ter mudado.

Editar uma célula que já existe (ex.: a coluna "Capítulo" de "Página de guarda" passar
de `11` para `11 e 14`): leia a tabela com `{"kind":"view","parentId":"m623b10av0d.42510"}`,
pegue o id do `paragraph` dentro da `cell` certa e faça
`{"op":"replace","target":{"kind":"blocks","ids":["<id do paragraph>"]},"with":{"as":"text","from":{"kind":"inline","content":"11 e 14"}}}`.
(Não use `find` com um texto curto como "11": ele aparece em muitos lugares.)

Chamadas exatas (copie e troque só o conteúdo):

```json
// Esqueleto do capítulo, antes do Glossário (update, engine prose)
{"ref":{"object":"node","id":"7e81d226-a758"},"engine":"prose",
 "container":{"kind":"project","id":"b9293322-4686-48b1-a4d2-716022f583c1"},
 "payload":{"ops":[{"op":"insert","target":{"kind":"blocks","ids":["m623b10av0d.14621"]},"side":"before",
   "source":{"as":"markdown",
     "blocks":{"s1":{"type":"pending","intent":"Capítulo 14: abertura e analogia"},
               "s2":{"type":"pending","intent":"As peças"}},
     "from":{"kind":"inline","content":"<?claude block s1?>\n\n<?claude block s2?>"}}}]}}
// A resposta traz "keys": {"s1":[<n>], ...} e o xml com os ids dos pending (ex.: m623b10av0d.72990).

// Preencher um pending
{"ops":[{"op":"replace","target":{"kind":"blocks","ids":["m623b10av0d.72990"]},
  "with":{"as":"markdown","from":{"kind":"inline","content":"## Capítulo 14 — ...\n\nTexto..."}}}]}

// Trocar um trecho exato
{"ops":[{"op":"replace","target":{"kind":"find","text":"trecho exato que existe uma vez"},
  "with":{"as":"text","from":{"kind":"inline","content":"texto novo"}}}]}
```

Leituras (`read`, mesmo `ref`, `engine` e `container`; só o `payload` muda):

| Para | `payload` |
|---|---|
| O que mudou desde a sua última edição | `{"kind":"view","sinceRev":77}` (use a `rev` da última resposta) |
| Índice de títulos (paginado: devolve `next` para continuar) | `{"kind":"view","outline":true}` |
| Achar títulos e ids | `{"kind":"search","pattern":"^Cap[íi]tulo \\d+\|^Gloss"}` |
| Ler um trecho inteiro | `{"kind":"search","blocks":{"first":"<id>","last":"<id>"}}` |
| Ler uma tabela ou bloco com filhos | `{"kind":"view","parentId":"m623b10av0d.42510"}` |
| Ver um desenho | `ref` do widget, `engine":"widget"`, `{"kind":"screenshot"}` |

Não existem `depth` nem `blocks` no `view` (dá `bad_request`).

**Modo Sugestão.** O conector avisa: o contexto de quem está vendo o doc traz
`"suggesting":true` quando ele está nesse modo, e o próprio retorno do conector lembra
a regra. Sem esse sinal, grave direto. Para propor em vez de gravar, `"suggest":true`
no `payload` (leia `guide(["topic.suggestions"])` antes). Se o conector recusar sugerir
algum bloco (imagem, desenho embutido), grave esse direto e diga a ele quais foram.
Quando ele disser "pode aceitar", aceite as sugestões que ele indicou pelo próprio
conector (o `guide` de sugestões ensina); não reescreva o texto.

**O slug e o link.** O livreto é um doc do Claude Docs guardado num artefato. O
artefato tem dois nomes para a mesma coisa: o link curto `Ps93sk9BRYcSED2H59UPgU` (para
humanos) e o slug `b9293322-4686-48b1-a4d2-716022f583c1` (para as ferramentas). Por isso
o `upload_asset` usa o slug e o `container` do Claude Docs usa o mesmo id.

**Plano B de ferramentas.** Se `upload_asset`, `SendUserFile` ou as ferramentas do
Claude Docs aparecerem só como "deferred", carregue com `ToolSearch` (`select:<nome>`).
Se não existirem na sessão: imagem vira bloco de código com a saída da serial (diga
ao Felipe que o print fica para depois); `SendUserFile` faltando, cite o caminho do
PNG; Claude Docs faltando, pare o capítulo e peça para ligar o conector.

Erros conhecidos do conector:

| Erro | Causa | Conserto |
|---|---|---|
| `same_anchor` | Dois `insert` no mesmo alvo e lado na mesma chamada | Junte num `insert` só |
| `unknown key ... blocks` em `read` | `view` não aceita `blocks` | Use `view` com `parentId`, ou `search` com `blocks:{first,last}` |
| Aviso `written_not_proposed` | Normal: foi gravado direto | Nada |
| `\uXXXX` no eco | Só exibição | Pode digitar os acentos direto |

## 8. Termos que já estão no glossário (não duplique)

Abort, Alinhamento, Anel (ring), `asm!`, Atômico (AtomicU64), Bootloader, Bump allocator,
Controlador de teclado (8042), `core` e `std`, CR2, Double fault (#DF), EOI (End Of
Interrupt), Exceção, Fault, Fila circular, Firmware (BIOS/UEFI), Framebuffer, GDT,
Hexadecimal, `hlt`, IDT, `iretq`, IRQ, IST (Interrupt Stack Table), KASLR, Kernel,
Layout (de teclado), `ltr`, `naked`, Página, Página de guarda, Page fault (#PF),
Pedido (request), PIC (8259), PIT, Pitch, Porta de I/O, Produtor e consumidor, QEMU,
Raio-X, Registrador, `RIP`, Scancode, Seletor, Serial (COM1), `sti` e `cli`, Stub,
Tique, Trap, Triple fault, TSS (Task State Segment), `unsafe`, Vetor, `volatile`.

Candidatos da aula 6: CR3, HHDM, Tabela de páginas (PML4), TLB, `invlpg`, Bitmap,
Endereço virtual x físico. "Página de guarda" já existe: atualize o capítulo dela se fizer sentido, não crie outra linha.

## 9. "Perguntas do leitor"

Quando o Felipe faz uma pergunta lateral boa durante a leitura (ex.: "pq sempre
referência ao C?", "se o u64 estourar, não tem nada além de 64 bits?"), responda no
chat E ofereça colocar no livreto. Se ele aceitar ("Sim quero sim, gostei"), vira uma
subseção `### Perguntas do leitor` no fim do capítulo que ele estava lendo, com a
pergunta nas palavras dele em citação e a resposta curta, com tabela se ajudar.

Se a pergunta é sobre algo que nenhum capítulo ensinou (ex.: "o que é um hypervisor?"),
ela vai no capítulo da aula em andamento.
Se a pergunta é sobre um conceito de outro capítulo (ex.: "pq o tratador é curto?",
que nasceu no cap. 12), ela vai no capítulo onde o conceito foi ensinado, e você diz
a ele onde colocou. Se servir a dois capítulos, fica no primeiro e o segundo ganha
uma frase "(ver Perguntas do leitor do capítulo 12)".
