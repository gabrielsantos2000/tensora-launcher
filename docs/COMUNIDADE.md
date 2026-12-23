# Comunidade: escopo e segurança

Escopo aprovado em 23/12/2026. Servidor, hospedagem e custos ficam para uma etapa própria. Detalha a fase 2 do [SPEC](../SPEC.md).

## 1. O que entra primeiro

O Tensora é um agregador de repositórios com notícias. A comunidade é um complemento: comentários e recomendações sobre esse conteúdo, não uma rede social.

**Objetivo:** a pessoa lê uma notícia ou abre um projeto e descobre o que outros devs acharam.

### Primeira versão

| Recurso | Como funciona |
|---|---|
| Página da notícia | Abre a partir do cartão, com ilustração, resumo, "Ler na íntegra", curtidas e comentários |
| Curtir notícia e comentário | Coração com contagem. Uma curtida por pessoa, que pode ser desfeita |
| Comentar notícia | Até 1.000 caracteres, com um nível de respostas. O autor pode editar e excluir; editado aparece marcado |
| Recomendar projeto | "Recomendo" ou "Não recomendo", com texto de 20 a 1.000 caracteres. Uma por pessoa por projeto |
| Perfil público | Nome, foto e @usuário do GitHub, data de entrada, recomendações e comentários |
| Denunciar e bloquear | Em todo comentário, recomendação e perfil |
| Moderação | Fila de denúncias, ações e recurso |
| Meus dados | Exportar tudo e excluir a conta |

Ler é livre. Curtir, comentar e recomendar exigem conta do GitHub e aceite das regras.

O perfil público começa desligado e é criado só quando a pessoa entra na comunidade. **Nunca são publicados:** projetos clonados, extensões instaladas, pastas, XP local e conquistas locais. O XP local fica de fora também porque pode ser falsificado.

### Fica para depois

- Voto de "útil", reputação e rankings: precisam de volume e de proteção contra votos combinados.
- Comentários livres em projetos: a recomendação já cobre o essencial.
- Notificações.
- Seguir pessoas, feed pessoal e publicações livres: não estão nos planos, porque mudariam a finalidade do produto e o enquadramento legal.
- Imagens e anexos: são o conteúdo mais difícil de moderar.
- Mensagens privadas: sem previsão.

### Pronto quando

1. Uma pessoa nova entra, comenta, edita e exclui sem ajuda.
2. Conteúdo denunciado chega à fila, e a decisão chega ao autor e a quem denunciou.
3. Excluir a conta remove o conteúdo dela da comunidade.
4. Sem internet, o restante do launcher funciona como hoje.

## 2. Regras da comunidade

Texto curto, mostrado antes da primeira participação:

1. Critique o projeto ou a ideia, não a pessoa.
2. Sem assédio, discriminação, ameaça ou conteúdo sexual.
3. Sem spam, recomendação paga ou combinada. Quem é autor do projeto precisa dizer.
4. Não publique dados pessoais, senhas ou chaves.
5. Não divulgue malware. Achou algo perigoso? Use a denúncia.

## 3. Moderação

### Denúncias

| Motivo | Prioridade | Meta de análise |
|---|---|---|
| Exploração de menores, ameaça grave, incentivo ao suicídio | Urgente | Oculto na hora da denúncia; análise assim que vista |
| Extensão maliciosa, dados pessoais expostos | Alta | 24 horas |
| Assédio, discriminação | Alta | 24 horas |
| Spam, fora do assunto, outros | Normal | 3 dias |

As metas são internas, não uma promessa pública, até sabermos o volume.

- Fora dos casos urgentes, denúncia não oculta conteúdo sozinha: isso evita ataques combinados.
- Quem abusa da denúncia perde o recurso temporariamente.
- Extensão denunciada como maliciosa recebe um aviso na página do projeto só depois da análise.

### Ações, da mais leve à mais grave

Manter → remover → advertir → suspender por 7 dias → banir.

Toda ação registra quem fez, quando, a regra violada e o motivo. O autor recebe a explicação e pode recorrer uma vez, em até 30 dias. Com mais de um moderador, outra pessoa analisa o recurso.

**No começo, há um só moderador: o dono do projeto.** Por isso, a abertura é por convite, com até 50 pessoas:

- O moderador gera códigos de uso único. A pessoa entra com o GitHub e informa o código uma vez.
- Sem convite, dá para ler tudo e usar o restante do launcher, mas não curtir, comentar nem recomendar.
- A comunidade abre para todos quando a fila de denúncias estiver em dia e a revisão jurídica, concluída.

### Contra spam

- Conta do GitHub com pelo menos 30 dias.
- Até 10 comentários por hora e 5 recomendações por dia.
- Nas primeiras 24 horas na comunidade, links não são aceitos.
- Texto repetido é recusado.

## 4. Segurança técnica

- **Entrar:** o servidor confirma com o GitHub que a autorização foi emitida para o Tensora, lê o id da conta, cria uma sessão própria e descarta a autorização. Ela não é guardada no servidor.
- **Identidade:** a conta é ligada ao id numérico do GitHub, porque o @usuário pode mudar de dono.
- **Sessão:** guardada no cofre do sistema, expira em 30 dias e pode ser encerrada em todos os aparelhos.
- **Permissões:** o servidor confere a autoria em toda edição e exclusão. O app nunca decide isso.
- **Texto:** só texto simples, sem HTML. Links mostram o endereço completo e abrem no navegador.
- **Limites:** validados no servidor, por conta e por endereço IP.
- **Moderadores:** papel separado, com 2FA ativo no GitHub e registro que não pode ser editado.
- **Segredos:** só no servidor, nunca no app nem no repositório.
- **Cópias:** backup diário criptografado, com restauração testada antes do lançamento.

## 5. Dados das pessoas

| Dado | Para quê | Guardado por |
|---|---|---|
| Id, @usuário, nome e foto do GitHub | Mostrar o autor | Enquanto a conta existir |
| Comentários, recomendações e curtidas | Funcionar a comunidade | Até a pessoa excluir |
| Denúncias e ações | Segurança e recursos | 1 ano (a confirmar) |
| Registros de acesso (IP, data e hora) | Segurança e obrigação legal | 6 meses (a confirmar) |

- Não coletamos e-mail, localização, biblioteca nem histórico de navegação no app.
- Sem publicidade e sem venda de dados.
- Excluir a conta apaga perfil e conteúdo em até 30 dias, inclusive dos backups. Respostas de outras pessoas ficam, sob "comentário excluído". Permanece só o que a lei obrigar.

## 6. O que a lei brasileira exige

Leitura feita por quem não é advogado. **Uma revisão jurídica é necessária antes de abrir ao público.**

| Tema | O que encontramos | Efeito no projeto |
|---|---|---|
| Menores de idade ([Lei 15.211/2025](https://www.planalto.gov.br/ccivil_03/_ato2023-2026/2025/lei/L15211.htm), ECA Digital) | "Rede social" é o serviço cuja **principal finalidade** é o compartilhamento entre usuários (art. 2º, III). A lei também alcança outros serviços de "acesso provável" por menores, o que exige três condições juntas: atratividade para eles, facilidade de acesso e risco significativo (art. 1º) | Pela nossa leitura, o Tensora não é rede social nem atrai menores em especial. Sem barreira de idade própria: vale a idade mínima do GitHub, 13 anos ou mais, conforme o país |
| Retirada e recurso (mesma lei, arts. 28 a 30; adotado por precaução) | Canal de denúncia público; conteúdo que viola direitos de menores sai após a comunicação, sem ordem judicial; o autor é avisado e pode recorrer | Fila, aviso com motivo e recurso desde a primeira versão |
| Conteúdo de terceiros ([decisão do STF, 2025](https://www.machadomeyer.com.br/inteligencia-juridica/direito-digital-e-protecao-de-dados/stf-muda-regime-de-responsabilizacao-das-plataformas)) | Plataformas podem responder por conteúdo ilícito sem ordem judicial prévia. Crimes contra a honra seguem regra própria. Há deveres de canal de atendimento, relatório anual e representante no Brasil | Canal de contato público e registro das decisões |
| Vazamento de dados ([ANPD](https://www.gov.br/anpd/pt-br/canais_atendimento/agente-de-tratamento/comunicado-de-incidente-de-seguranca-cis)) | Incidente que exige comunicação deve ser informado à ANPD e às pessoas em 3 dias úteis | Plano de resposta escrito antes do lançamento |

**Perguntas para o advogado:**

1. Concorda que o Tensora não é "rede social" nem serviço de "acesso provável" por menores? O [Decreto 12.880/2026](https://www.planalto.gov.br/ccivil_03/_ato2023-2026/2026/decreto/D12880.htm) não trata de comentários como recurso secundário e permite à ANPD rever o enquadramento.
2. Seguir a idade mínima do GitHub é suficiente?
3. Quais registros guardar, e por quanto tempo?
4. É melhor operar como pessoa física ou abrir empresa antes?

## 7. Decisões tomadas

| Decisão | Escolha |
|---|---|
| Idade para participar | A mesma do GitHub, sem barreira própria. Muda se a revisão jurídica recomendar |
| Abertura | Por convite, até 50 pessoas |
| "Não recomendo" | Permitido, com texto obrigatório |

## 8. Antes de abrir ao público

- [ ] Termos de uso e política de privacidade em português e inglês
- [ ] Revisão jurídica das perguntas acima
- [ ] Canal de contato e plano de resposta a incidentes
- [ ] Teste de restauração do backup
- [ ] Teste de segurança: editar conteúdo alheio, burlar limites e forjar sessão
