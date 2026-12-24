# Tensora Launcher: especificação do projeto

Versão 0.4, 22/12/2026. Rascunho para revisão.

**Mudou na 0.3:** o launcher não roda mais projetos. Entraram a clonagem em pasta escolhida pelo usuário e as integrações com agentes de código.

## 1. Visão

Um launcher desktop para projetos open source: descobrir um repositório do GitHub, clonar onde quiser e, quando ele for uma extensão para agentes de código, instalar direto no Claude Code, Codex ou OpenCode. Tudo com progressão gamificada e comunidade.

**Público inicial:** devs e estudantes que usam agentes de código e querem descobrir projetos e extensões confiáveis.

**Sucesso do MVP:** em um conjunto fixo de 10 repositórios com skills, pelo menos 9 são detectados e instalados corretamente nos três agentes, sem o usuário editar arquivos.

### Diferencial

Já existem apps que gerenciam skills e MCP em vários agentes, como HarnessKit, SkillDock e Anvil (este também em Tauri). Instalar em vários agentes, sozinho, não diferencia o produto. A aposta é a combinação:

1. Descoberta de qualquer repositório, não só de extensões.
2. Avaliações da comunidade sobre o que vale instalar.
3. Transparência sobre o que cada extensão contém antes da instalação.
4. Progressão gamificada.

### Princípios

1. O launcher funciona sem conta. Busca e clonagem exigem internet; a biblioteca funciona offline.
2. O launcher não executa código dos repositórios.
3. Nenhuma configuração de agente é alterada sem mostrar a mudança e pedir confirmação.
4. O que é essencial é gratuito. Paga-se por personalização e conveniência.
5. Pontos nunca podem ser comprados.

### Fora do escopo

- Instalar dependências ou rodar projetos (pode ser reavaliado no futuro).
- Hospedar cópias dos repositórios.
- Substituir o editor de código ou um cliente Git completo.
- Aplicativo mobile.

## 2. Fases

| Fase | Entrega | Precisa de servidor? |
|---|---|---|
| 1. Launcher | Busca, clonagem, biblioteca, skills e plugins, XP local | Não |
| 2. Comunidade | Login, perfil público, avaliações, comentários, moderação | Sim |
| 3. Conteúdo | Servidores MCP, notícias de IA, link para doações | Não |
| 4. Assinatura | Personalização e sincronização | Sim |

Uma fase só começa quando a anterior estiver em uso real.

## 3. Requisitos

### Fase 1: Launcher

**Descobrir**
- F1.1 Buscar repositórios por texto, linguagem, tópico e número de estrelas.
- F1.2 Ver a página do projeto: README, licença, linguagem, estrelas e último commit.
- F1.3 Guardar resultados em cache e avisar quando o limite da API for atingido.
- F1.4 Conectar uma conta GitHub, opcionalmente, para ampliar o limite da API.
- F1.5 Ter uma seção "Para agentes" e marcar na página os agentes compatíveis.

**Clonar**
- F1.6 Clonar repositórios públicos com progresso e cancelamento.
- F1.7 Escolher a pasta de destino a cada clonagem, com a última usada como sugestão.
- F1.8 Nunca sobrescrever uma pasta existente.

**Integrar com agentes**
- F1.9 Detectar quais agentes estão instalados: Claude Code, Codex e OpenCode.
- F1.10 Detectar no repositório skills (`SKILL.md`) e marketplaces do Claude Code (`.claude-plugin/marketplace.json`).
- F1.11 Escolher os itens, os agentes e o alcance: usuário (todos os projetos) ou um projeto específico.
- F1.12 Antes de instalar, mostrar origem, commit, arquivos de destino, scripts incluídos e comandos.
- F1.13 Listar, atualizar e remover o que foi instalado pelo launcher. Atualizações mostram as diferenças.
- F1.14 Abrir um projeto clonado no agente escolhido, em um terminal.
- F1.19 Assistente, em um painel à direita que abre e fecha (Ctrl+L) sem sair da tela atual: conversar com o agente instalado para achar repositórios. O agente só transforma a conversa em até 3 buscas; o Tensora busca no GitHub e mostra até 12 projetos. Cada busca também abre no catálogo. A pessoa escolhe o agente e o modelo, e cada agente lembra o seu. As 100 conversas mais recentes ficam no histórico, só neste computador, e podem ser apagadas.

**Biblioteca**
- F1.15 Listar projetos clonados com último uso e tamanho em disco.
- F1.16 Abrir a pasta ou o editor configurado.
- F1.17 Avisar sobre commits novos. Atualizar só se não houver alterações locais.
- F1.18 Remover da biblioteca e, em opção separada com confirmação, mover os arquivos para a Lixeira.

**Favoritos e novidades**
- F1.20 Favoritar um projeto pelo coração do cartão ou da página, sem clonar. Fica só neste computador e abre sem internet.
- F1.21 Organizar favoritos em coleções. Um projeto pode estar em várias. Excluir a coleção não tira os favoritos, e favoritar de novo devolve o projeto às coleções dele.
- F1.22 Novidades: a última versão estável de cada projeto clonado ou favorito, com contador no menu. A primeira versão conhecida é só o ponto de partida e não conta como nova.
- F1.23 "Me explique este projeto" e "Resumir" uma versão, pelo agente que a pessoa escolher, em pt-BR ou en.
- F1.24 Selo de verificado nos projetos publicados por contas oficiais de empresas e projetos conhecidos.
- F1.25 Notificações: clonagem, conquistas e níveis, versões novas e edição de notícias.
- F1.26 Continuar na bandeja do Windows ao fechar a janela.

### Fase 2: Comunidade

Escopo da primeira versão, moderação e privacidade: [docs/COMUNIDADE.md](docs/COMUNIDADE.md).

- F2.1 Entrar com GitHub e ter um perfil público.
- F2.2 Avaliar um projeto ou extensão (recomendo ou não recomendo) com texto. Uma avaliação por pessoa por item.
- F2.3 Comentar, responder, editar e excluir o próprio conteúdo.
- F2.4 Marcar uma avaliação como útil.
- F2.5 Denunciar conteúdo ou extensão maliciosa e bloquear usuários.
- F2.6 Dar a moderadores uma fila de denúncias, com registro das ações.
- F2.7 Exportar os próprios dados e excluir a conta.
- F2.8 Abrir uma notícia em página própria, com comentários das pessoas e curtidas de coração. O `id` da notícia liga a página aos comentários e não muda depois de publicado.

### Fase 3: Conteúdo

- F3.1 Configurar servidores MCP nos três agentes.
- F3.2 Exibir notícias de IA em edições diárias, em pt-BR e en, com 3 a 5 notícias (até 6). Em dia fraco, menos.
- F3.3 Cada notícia tem título, resumo próprio, fonte e link para a íntegra. O texto original não é copiado.
- F3.4 Uma pessoa aprova cada edição antes de publicar. Sem aprovação, o app continua com a anterior.
- Relevância decide a seleção: impacto em quem programa, repercussão e número de fontes. Nenhuma empresa domina a edição: até 2 manchetes por empresa e 1 destaque por edição.
- O Início mostra as últimas notícias logo abaixo do topo: uma grande e três menores. Em edição curta, os dias anteriores completam.
- Notícias é o segundo item do menu, com o selo "Nova" até a edição ser aberta.
- Trocar de dia no topo da tela e filtrar por tema e por fonte, em todos os dias.
- O cartão abre a página da notícia, com ilustração, resumo, texto completo próprio (3 ou mais parágrafos por idioma), outras fontes consultadas, "Ler na íntegra" e outras 3 notícias da edição, primeiro as do mesmo tema. Curtidas e comentários entram nela na fase 2.
- Cada notícia tem uma ilustração própria em `editions/art/<id>.svg` (320 × 180, fundo transparente, sem logos de terceiros). O app a desenha em pontos.
- O app busca as edições na branch `noticias` deste repositório (`NEWS_URL`, em `lib.rs`) ao abrir e a cada hora, sem usar a conta da pessoa. Guarda as 14 mais novas para ler sem internet.
- A pasta tem um `index.json` e um arquivo por edição, que nunca muda: correção sai com outro número, e o que sai do índice some do app. O conteúdo é validado no núcleo; notícia que a versão do app não entende fica de fora.
- Quando a comunidade tiver servidor, ele pode entregar os mesmos arquivos e ganhar um painel para publicar.
- Uma edição vai junto com o app, para a primeira abertura sem internet. O passo a passo está em [news/REDACAO.md](news/REDACAO.md).
- Site que recusa leitura automática entra só com o que o próprio feed informa.
- F3.5 Exibir um link para doações.
- F3.6 Comparar no assistente os projetos encontrados e responder "qual é o melhor para mim?". O agente passaria a ler descrições de repositórios, que são conteúdo não confiável: valem as mesmas regras de F1.23.

MCP fica fora do MVP porque cada servidor pede comando, variáveis e chaves próprias, e o formato de configuração muda entre os agentes.

### Fase 4: Assinatura

- F4.1 Vender temas, molduras e perfil animado.
- F4.2 Sincronizar biblioteca, configurações, notas e a lista de extensões entre computadores. Código e chaves não são enviados.
- F4.3 Manter o acesso e a exportação dos dados após o cancelamento.

O provedor de pagamento e o preço serão decididos nesta fase.

## 4. Integração com agentes

| | Claude Code | Codex | OpenCode |
|---|---|---|---|
| Skill, usuário | `~/.claude/skills/` | `~/.agents/skills/` | `~/.config/opencode/skills/` |
| Skill, projeto | `.claude/skills/` | `.agents/skills/` | `.opencode/skills/` |
| Plugins no MVP | Pela CLI `claude plugin` | Não | Não |
| MCP (fase 3) | `claude mcp add` | `codex mcp add` | `opencode mcp add` |

Caminhos conferidos na documentação ou em buscas sobre ela em 22/12/2026. Devem ser testados com as versões reais antes da implementação, pois já mudaram: páginas antigas do Codex citam `~/.codex/skills`, e o OpenCode tem documentação V1 e V2.

### Regras

- Skills são copiadas, não vinculadas ao clone. Apagar ou atualizar o clone não altera o agente.
- O OpenCode também lê `.claude/skills` e `.agents/skills`. Se a skill já estiver visível por um desses caminhos, o launcher não a duplica.
- Se já existir uma skill com o mesmo nome, o launcher pergunta; nunca substitui em silêncio.
- Quando o agente tem um comando oficial para a tarefa, ele é preferido à edição direta de arquivos.
- O launcher só remove o que ele mesmo instalou. Se o usuário alterou os arquivos, avisa antes.
- Só são instalados plugins cujo conteúdo está no próprio repositório. Os que vêm de outro lugar ou instalam dependências são mostrados com o motivo, porque não podem ser revisados antes.
- O commit que o Claude Code baixou é comparado com o revisado antes e depois de instalar.
- Remover um plugin não remove o catálogo do Claude Code, que pode ter outros plugins em uso.
- Um novo agente é adicionado com um novo adaptador, sem mudar o restante do app.

### Pasta base e página do repositório

- A primeira pasta escolhida vira a pasta base. Depois, só os Ajustes a mudam; "Trocar pasta" vale para um clone.
- A página do repositório usa 5 chamadas à API do GitHub, que aceita 60 por hora sem conta e 5.000 com conta. As respostas ficam guardadas por 6 horas.
- README longo aparece recolhido, com "Mostrar mais".
- Projetos similares são os mais populares com o mesmo tópico e linguagem, a partir de 100 estrelas.

### Novidades

- Consulta ao abrir o app e a cada hora. Cada projeto é consultado no máximo a cada 6 horas; "Verificar agora" reduz para 5 minutos.
- Por rodada, até 20 projetos sem conta e 100 com conta, os mais atrasados primeiro. Ao atingir o limite do GitHub, a rodada para e o app mostra o que já tinha.
- Só aparecem projetos que publicam versões no GitHub. Pré-lançamentos ficam de fora.

### Notificações

- O Tensora desenha o próprio aviso: insígnia, foto do dono ou ilustração em pontos, texto, XP e o planeta ao fundo. O quadro do Windows não permite esse visual.
- Ele fica 7 segundos no canto de baixo, à direita, um por vez, sem tirar o foco. Com o mouse em cima, o tempo para. O som é o de notificação do Windows.
- Com jogo ou apresentação em tela cheia, ou sessão bloqueada, o aviso vai para a Central de Notificações do Windows.
- O clique traz a janela para a frente e abre o projeto, a notícia, as conquistas ou as novidades.
- Clonagem e conquistas só avisam com a janela em segundo plano: com ela em uso, o próprio app já mostra.
- Cada versão avisa uma vez. Duas ou mais na mesma verificação viram um aviso só. A primeira versão conhecida não avisa.
- Uma edição de notícias avisa quando chega. Na primeira abertura do app, não avisa.
- Só funcionam com o app aberto, minimizado ou na bandeja. Cada tipo pode ser desligado nos Ajustes.
- As imagens passam pelo disco porque o Windows exige arquivo, e são apagadas depois de três dias.

### Bandeja

- Fechar a janela esconde o app perto do relógio, para os avisos continuarem. Na primeira vez, um aviso explica isso.
- Clicar no ícone traz a janela de volta. O menu tem "Abrir o Tensora" e "Sair".
- Vem ligado e pode ser desligado nos Ajustes. Desligado, ou se o ícone não puder ser criado, fechar encerra o app.
- Só um Tensora por vez: abrir de novo mostra o que já está aberto.
- Não abre sozinho com o Windows.

### Verificado

- Vale para a conta que publica, e por isso para todos os projetos dela. Cópia (fork) em outra conta não recebe o selo.
- A lista fica no app, em `officialAccounts.ts`. Para entrar, a conta precisa ter o domínio verificado pelo GitHub ou ser apontada pelo site oficial. Só a verificação do GitHub não basta: a Nous Research, do Hermes Agent, não tem.
- A conta é reconhecida pelo número, e não pelo nome: `facebook`, por exemplo, hoje é de outra conta.
- O selo confirma quem publica. Não diz que o código é seguro.
- Ninguém paga para ter o selo.

### Listas do Início

- **Populares do GitHub**: criados no último ano, com pelo menos 1.000 estrelas.
- **Com mais estrelas**: recorde de todos os tempos.
- **Em alta**: criados nos últimos 30 dias, com pelo menos 100 estrelas. O GitHub não oferece API para a página Trending, então projeto antigo que voltou a crescer não aparece.
- Todas ordenam por estrelas e mostram 12 projetos. Cada lista só é buscada quando aberta.

### Perfil

- Aparece só com a conta do GitHub conectada e só para o próprio usuário. O perfil público é da fase 2.
- Junta dados públicos do GitHub (bio, seguidores, até 12 repositórios próprios e 12 com estrela) com biblioteca, nível e insígnias locais.
- Nome, foto e bio são editados no GitHub.

## 5. Regras de gamificação

Existem dois saldos, porque eventos locais podem ser falsificados:

- **XP local:** calculado no computador, visível só para o usuário.
- **Reputação:** calculada pelo servidor com eventos verificáveis. É a única usada em perfil público e rankings.

| Evento | XP local | Reputação | Limite |
|---|---:|---:|---|
| Abrir um projeto clonado no editor ou agente pela primeira vez | 50 | 0 | 1 por projeto, 3 por dia |
| Explorar uma linguagem nova | 100 | 0 | 1 por linguagem |
| Instalar uma extensão de um repositório novo | 50 | 0 | 1 por repositório, 3 por dia |
| Avaliação marcada como útil | 0 | 10 | 5 votos por avaliação |
| PR aceito em projeto de terceiros | 0 | 200 | 3 por mês |

- Só clonar, abrir o app ou comentar não dá pontos.
- "Explorar uma linguagem" é abrir um projeto clonado cuja linguagem principal, segundo o GitHub, seja nova para o usuário.
- O total para atingir o nível `n` é `50 × n × (n − 1)`: nível 2 com 100, nível 5 com 1.000, nível 10 com 4.500.
- O dia é o do relógio local. Acima do limite diário, a ação conta para as conquistas, mas vale 0 XP; repetida em outro dia, recebe os pontos.
- Abrir só a pasta do projeto não dá pontos.
- Um erro ao registrar XP nunca impede a ação principal.
- Pontos de conteúdo removido pela moderação são revertidos.
- Sequências contam semanas ativas, não dias, e não geram punição. Ainda não implementadas.

**Conquistas iniciais:** Primeiro Clone (Comum), Poliglota (5 linguagens, Incomum), Colecionador (10 projetos explorados, Rara), Arqueólogo (explorar um projeto sem commits há 2 anos, Rara), Agente Duplo (extensões em 2 agentes, Lendária) e, na fase 2, Primeiro PR Aceito.

## 6. Arquitetura

### Stack

| Camada | Escolha | Motivo |
|---|---|---|
| Aplicativo | Tauri 2 | Núcleo em Rust e WebView do sistema, sem embutir o Chromium |
| Interface | React + TypeScript | Facilita README em HTML, animações e temas |
| Assíncrono | Tokio | Rede, clonagem e arquivos simultâneos |
| HTTP | reqwest | Cliente para GitHub, feeds e servidor |
| Git | git2 | Clona com progresso sem exigir Git instalado |
| Banco local | SQLite via sqlx | Um arquivo, com migrações |
| Segredos | keyring | Token no cofre do sistema operacional |
| Servidor (fase 2) | Axum + PostgreSQL | Mesma linguagem e tipos do aplicativo |

### Componentes

```text
Interface (React)
    | comandos e eventos do Tauri
    v
apps/desktop (Tauri: fronteira fina, sem regra de negócio)
    |
    v
crates/core (casos de uso e regras)
    |-- crates/github    API do GitHub e cache
    |-- crates/git       clonagem e atualização
    |-- crates/agents    detecção, leitura e instalação de skills
    |-- crates/storage   SQLite
    `-- crates/domain    tipos, XP e conquistas
                             ^
apps/server (Axum, fase 2) --'
```

### Estrutura do repositório

```text
apps/
  desktop/        src-tauri/ e ui/
  server/         fase 2
crates/
  core/  domain/  github/  git/  agents/  storage/
docs/
```

### Regras de arquitetura

- `domain` não acessa rede, disco ou banco.
- A interface não executa comandos nem acessa o banco; ela só chama comandos do Tauri.
- Planejar e aplicar são etapas separadas. A tela de confirmação mostra o mesmo plano que será aplicado.

```rust
/// Calcula o que seria feito, sem alterar nada.
pub fn plan(home, source_root, source, skills, agents, scope, managed) -> Result<InstallPlan>;
/// Ou tudo muda, ou nada muda. O resultado ainda pode ser desfeito.
pub fn apply(plan: &InstallPlan, source_root: &Path) -> Result<Applied>;
```

Os três agentes usam o mesmo formato de skill e só mudam de pasta, então são um `enum Agent` em vez de um adaptador por agente. Plugins usam a CLI oficial do Claude Code, em `claude.rs`, com o mesmo formato de plano.

### Fluxo de instalação

`Detectado → Plano exibido → Confirmado → Aplicando → Instalado | Revertido`

Se a cópia falhar no meio, as mudanças em arquivos são desfeitas. Falhas da CLI do agente são exibidas como vieram.

### Dados locais

| Tabela | Conteúdo |
|---|---|
| `projects` | Repositório, caminho, commit, último uso |
| `extensions` | Skills: origem, commit, agentes, alcance, arquivos e hashes |
| `plugins` | Plugins: origem, commit, id, alcance, arquivos e hashes |
| `xp_events` | Tipo, origem, pontos, data. O total é sempre derivado daqui |
| `achievements` | Conquista e data |
| `api_cache` | Resposta, ETag, validade |
| `settings` | Preferências, sem segredos |

## 7. Segurança e privacidade

- **Risco principal:** uma skill ou plugin é instrução, e às vezes código, que o agente seguirá com as permissões dele. O launcher não executa nada, mas instalar algo malicioso ainda pode causar dano.
- O plano destaca scripts, hooks e servidores MCP incluídos. O app não afirma que uma extensão é "segura"; mostra o que ela contém.
- Atualizações nunca são automáticas, porque uma extensão confiável pode mudar.
- Caminhos vindos do repositório são validados: nada de `..`, caminhos absolutos ou links simbólicos para fora da pasta da skill.
- No assistente, o agente roda sem ferramentas, em uma pasta própria do Tensora, e recebe só a conversa. Os resultados do GitHub não voltam para ele, porque descrição de repositório é conteúdo não confiável. O login é o do próprio agente: o Tensora não lê nem guarda credenciais dele.
- A lista de modelos vem do próprio agente: nomes de família no Claude Code, a lista que o Codex baixou para a conta e `opencode models`. O nome escolhido é validado antes de ir para a linha de comando. Explicar um projeto e resumir uma versão usam sempre o modelo padrão.
- Clonar não executa hooks nem scripts do repositório.
- Explicar um projeto e resumir uma versão fazem o agente ler texto de terceiros. Vale para Claude Code, Codex e OpenCode, sempre com as ferramentas desligadas: `--tools ""` no primeiro; terminal, busca, conectores e plugins desativados, com sandbox de leitura, no segundo; um agente próprio com todas as permissões negadas no terceiro. O texto vai como dado em JSON, a resposta vira campos de texto puro, e trechos com endereço de site são descartados. A resposta fica guardada por 30 dias para não gastar a conta de novo.
- Abrir o projeto em um agente ou editor passa a valer as regras de confiança dessa ferramenta.
- O README é conteúdo não confiável: HTML sanitizado, sem scripts, com CSP restritiva e links abertos no navegador.
- Permissões do Tauri limitadas ao mínimo por janela.
- Login pelo device flow do GitHub, sem segredo embutido no app e sem pedir escopo: só leitura de dados públicos.
- A autorização fica no cofre do sistema e nunca chega à interface nem ao banco. Se o GitHub a recusar, o app sai da conta e continua sem ela.
- "Sair" apaga a autorização deste computador. Revogá-la de vez é feito nas configurações do GitHub.
- Telemetria desligada por padrão.
- A fase 2 exige termos de uso, política de privacidade e adequação à LGPD antes do lançamento.

## 8. Qualidade

- Plataformas: Windows 11 primeiro; Linux em seguida; macOS depois.
- Metas: abrir em até 2 segundos e nunca travar a interface durante clonagem ou instalação.
- CI com `cargo fmt`, `clippy`, testes e verificação de tipos da interface.
- Testes dos adaptadores em pastas temporárias, nunca na configuração real do desenvolvedor.
- Atualizações do app assinadas.

## 9. Decisões

**Tomadas:** nome Tensora Launcher e identidade em [docs/DESIGN.md](docs/DESIGN.md); Tauri 2 com React; launcher não roda projetos; pasta escolhida pelo usuário.

**Em aberto:**

| # | Decisão | Recomendação |
|---|---|---|
| 1 | Licença | GPL-3.0 no app e AGPL-3.0 no servidor, para que versões modificadas distribuídas ou oferecidas em rede continuem abertas |
| 2 | Idioma | Português e inglês desde o início |

## 10. Ordem de construção da fase 1

1. Base do Tauri, banco local e busca.
2. Clonagem em pasta escolhida e biblioteca.
3. Detecção de agentes e instalação de skills.
4. Plugins do Claude Code e abertura de projetos nos agentes.
5. XP e conquistas.
6. Instalador para Windows.
