# carro-diag — ler o Gol 2003 pelo celular

Diagnóstico do VW Gol 2003 1.0 8V (central Magneti Marelli IAW 4SV) pelo Galaxy A12, sem root, com o cabo KKL 409.1
(chip FTDI) e o hub Ugreen CM512. **Fase: app Univo Injeção (100% Rust) pronto em simulação**; falta o primeiro teste com o cabo.

| Para | Abra |
|---|---|
| O que fazer quando o cabo chegar | `docs/PRIMEIRO-TESTE.md` |
| O que foi comprado e o que conferir | `docs/MATERIAIS.md` |
| Como o carro e a central funcionam (protocolo, grupos, valores normais, fontes) | `docs/PESQUISA.md` |
| Códigos de falha | `docs/falhas-4lv.md` |
| Como será o app (telas, segurança, ponte com os Univo, fases) | `docs/BLUEPRINT.md` |
| Os dados que o app e os Univo usam para explicar leituras | `conhecimento/4sv.json` |
| Programas de terceiros conferidos (hash) | `terceiros/LEIA-ME.md` |

Regra principal: **ler é livre; escrever na central só com o "sim" do Rafael, carro parado**; codificar, gravar adaptação,
EEPROM/flash e imobilizador são proibidos. Nunca mexer no celular dirigindo.

Resumo para quem chega agora: o ELM327 comum não serve (o Gol 2003 é anterior ao OBD brasileiro e fala o KW1281 da VW);
o cabo KKL serve. Ligação: celular → hub CM512 → cabo → conector de 16 pinos nos pés do motorista (pino 7 = linha K).
Primeiro teste só lendo: identificação, falhas e grupos 1–6, 10, 30–33, 50–62 e 99.
