<p align="center"><img src="assets/demo.gif" alt="ARA 173 Atendimento Humanizado em ação" width="820"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo ARA 173" width="96"></p>

# ARA 173 — Atendimento Humanizado

> Cliente difícil não é adversário: é alguém com um problema esperando acolhimento e prazo.

Ferramenta de prática para atendimento: treine **respostas a clientes difíceis** com nota por **acolhimento, clareza, resolução e tom** — frases defensivas como "acalme-se" e "isso não é problema meu" derrubam a nota —, veja a **emoção** classificada de quem escreveu e organize a **fila** por prioridade (emoção + urgência).

Faz parte da família **1xx Fundamentos & Aprendizado** dos agentes ARA.
Roda **100% local e privado**: servidor só em `127.0.0.1:1730`, sem rede
externa, sem CDN, sem telemetria, só biblioteca padrão de Rust e zero
dependências. Nenhum dado sai da sua máquina.

## O que ele faz

- **Avaliação humanizada da resposta** — acolhimento (nomear o sentimento), clareza (passo, prazo, protocolo), resolução (o que já foi feito) e tom sem defensividade.
- **Classificação de emoção** — irritado, ansioso, confuso ou neutro, a partir da mensagem do cliente.
- **Fila priorizada** — emoção e urgência ordenam quem atender primeiro.
- **CLI + API JSON + interface web** — mesmo núcleo nos três, tudo offline, sem crates externas.

## Demo (saída real, determinística e offline)

```console
$ ./bin/ara173 demo
ARA 173 — Atendimento Humanizado · demo offline (referência 2026-12-16, dados fictícios)
Cliente irritado (urgência 5, prioridade 100): resposta 100/100 (exemplar)
  "Isso é um absurdo!! Meu pedido atrasou de novo, nunca mais compro aqui"
Cliente ansioso (urgência 4, prioridade 76): resposta 0/100 (fria ou defensiva)
  "Preciso do reembolso urgente, estou preocupado com a fatura"
  ⚠ tom defensivo: "você que" coloca o cliente como adversário
  ⚠ tom defensivo: "não é problema" coloca o cliente como adversário
  ⚠ tom defensivo: "acalme-se" coloca o cliente como adversário
Cliente ansioso (urgência 3, prioridade 62): resposta 82/100 (humanizada)
  "Quando meu pedido chega? Estou ansioso"
Cliente confuso (urgência 2, prioridade 38): resposta 82/100 (humanizada)
  "Não entendi como funciona a troca, pode explicar?"
Nota média das respostas: 66/100
Resumo: 4 caso(s) na fila, nota média 66/100 · atender primeiro: cliente irritado (prioridade 100)
```

## Interface

![Print da interface](assets/print.png)

Dashboard escuro rosa/vinho com cartões de vidro e neon rosa: o herói é a **conversa em balões** (cliente de um lado, você do outro), com cenários em pílulas, medidor de acolhimento e a fila priorizada ao lado. Editar a resposta recalcula via API local.

## Gráfico gerado pelo próprio código

![Gráfico da demo](assets/grafico.svg)

O comando `grafico` regenera `assets/grafico.svg` byte a byte a partir dos
dados fixos da demo; o `make check` confere com `diff`.

## Como rodar

Pré-requisito: Rust (cargo/rustc estáveis; nenhuma crate externa é baixada).

```console
./bin/ara173 demo                                  # demonstração offline
./bin/ara173 avaliar exemplo/atendimento-exemplo.json   # comando principal no exemplo
./bin/ara173 grafico assets/grafico.svg            # regenera o gráfico
./bin/ara173 serve                                 # http://127.0.0.1:1730
./bin/ara173 --version
```

Ou pelos atalhos: `make demo`, `make serve`, `make test`, `make check`.

## API JSON (só localhost)

| Rota | Método | O que devolve |
|---|---|---|
| `/api/health` | GET | `{"ok":true,"agente":"ara173","porta":1730}` |
| `/api/demo` | GET | resultado completo da demo determinística |
| `/api/avaliar` | POST | avalia os casos enviados em JSON e devolve a fila priorizada |

Formato de entrada: veja `exemplo/atendimento-exemplo.json` (`casos` com `cliente`, `resposta` e `urgencia` de 1 a 5).

## Testes

```console
make check   # testes + gráfico byte a byte + demo + exemplo
```

7 testes de integração (`cargo test`) cobrindo núcleo (emoções, resposta humanizada × defensiva, ordem da fila, urgência inválida), parser JSON próprio, demo/gráfico determinísticos e servidor real (health, página, demo, POST e erros 400/404).

## Privacidade e limites honestos

- Nada é enviado para fora: sem contas, sem nuvem, sem analytics. Os textos
  que você digita ficam na memória do processo local.
- A avaliação é heurística por marcadores de texto: treina o hábito de acolher e dar prazo, mas não substitui empatia de verdade nem resolve o problema do cliente sozinha.
- É uma ferramenta de prática e reflexão para iniciantes, não substitui
  mentoria, terapia, aconselhamento jurídico ou experiência real.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
