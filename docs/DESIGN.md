# Identidade visual do Tensora Launcher

Resumo do Design System 1.0, como aplicado no app. O nome completo é Tensora Launcher; o logo usa só TENSORA. Slogan: **Explore beyond the code.** Assinatura: Discover · Build · Evolve.

## Princípios

- Preto e branco primeiro: fundos em preto e cinza neutro, texto claro e ação principal em branco.
- Roxo é a cor secundária: seleção, progresso, foco e links. Sem neon.
- O conteúdo fica em um painel arredondado sobre o fundo preto, como nos launchers de jogos.
- Dourado (`#C6A86A`) só para raridade e reconhecimento. Estrelas do GitHub não são douradas. A exceção é o próprio símbolo.
- Raridades: Comum cinza, Incomum verde, Rara azul, Épica roxa, Lendária dourada, sempre com o nome escrito. As cores são os tokens `--rarity-*`; insígnias bloqueadas ficam apagadas e continuam com a raridade escrita.

## Onde fica cada coisa

| Item | Arquivo |
|---|---|
| Cores e fontes | `apps/desktop/src/tokens.css` |
| Símbolo e nome | `apps/desktop/src/brand/` |
| Fontes dos ícones do app | `design/icon.svg` e `design/icon-small.svg` |
| Símbolo de uma cor | `design/mark-mono.svg` |
| Licenças de fontes, ícones e bibliotecas | `apps/desktop/public/licenses/` (as das bibliotecas saem de `design/licenses.mjs`) |

Componentes usam apenas os tokens, nunca cores diretas. Um tema novo só precisa redefinir os tokens.

O `icon.ico` usa a versão simplificada (portal e estrela) até 32 px, porque a órbita some nesses tamanhos, e a completa a partir de 48 px. O comando `tauri icon` sozinho não faz essa separação.

## Regras

- Títulos em Space Grotesk, interface em Inter, caminhos e código em JetBrains Mono.
- Ícones Lucide de 16 ou 20 px, com traço de 1,75.
- Cantos: 18 px em cartões e painéis, 12 px em botões e campos, 8 px em blocos de código. Botões com 40 px de altura.
- Foco visível de 2 px em `--brand-light`, porque o roxo principal tem pouco contraste sobre os painéis.
- Transições de 150 ms, desligadas com `prefers-reduced-motion`.
- Contraste WCAG 2.2 AA; nenhum estado depende só da cor.
