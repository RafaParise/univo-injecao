# Univo Injeção ↔ Univos (o que as IAs recebem e como usar) — 09/12/2026

O app Univo Injeção (100% Rust, `br.univo.injecao`, A12) grava; o coletor `univo-telemetria` do PC importa; univo-core,
univo-windows e univo-android leem para analisar, comparar semanas e sugerir melhorias no app.

## O que chega

| Onde | O quê | Quando |
|---|---|---|
| `tel.db` do PC (`~/.local/share/univo-telemetria/tel.db`, tabela `minuto`: ts, disp, chave, n, media, minimo, maximo) | médias por minuto: `carro.rpm`, `carro.agua_c`, `carro.lambda_pct`, `carro.bateria_v`, `carro.coletor_mbar`, `carro.injecao_ms`, `carro.velocidade_kmh`, `carro.consumo_lh` | só com o cabo de verdade ligado na central |
| idem | `carro.hodometro_km` e `carro.cuidado.<item>_pct` (quanto do prazo de cada manutenção já foi usado: 100 = vencido) | quando o Rafael informa o hodômetro ou marca "feito hoje", e ao abrir o app |
| celular `Android/data/br.univo.injecao/files/telemetria/AAAA-MM-DD.jsonl` | cada leitura (offline; vai ao PC pela cópia do celular) | só cabo de verdade |
| celular `.../files/spool/carro-*.jsonl` e `cuidados-*.jsonl` | o que o coletor importa (pasta lida por `univo-telemetria/src/spool.rs`) | — |
| relatórios salvos pelo app (página RELATÓRIO) | texto com saúde, falhas, consumo, prevenção | quando o Rafael toca SALVAR |

Itens de cuidado (`<item>`): oleo_motor, oleo_cambio, arrefecimento, fluido_freio, correia_dentada, filtro_ar,
filtro_combustivel, velas, calibragem, rodizio, pneus, freios, bateria, palhetas. Prazos em `crates/univo-injecao/src/cuidados.rs`
(cada um com [Certo]/[Provável]/[Palpite]; o manual do Gol G3 não foi achado em fonte oficial).

## Regras para as IAs

1. **Simulação nunca é dado.** O app só grava com o cabo real (`Conexao::grava_telemetria`); se aparecer `carro.*` sem o
   cabo ter chegado (antes de 17–28/12/2026), é erro: avisar, não analisar.
2. Análise útil: lambda muito tempo pobre (>110% ou correção alta), água acima de 105 °C, bateria abaixo de 13,2 V com motor
   ligado, marcha lenta instável, consumo subindo semana a semana, cuidado acima de 90%.
3. Diagnóstico sempre com [Certo]/[Provável]/[Palpite] e fonte (`conhecimento/4sv.json`, `docs/PESQUISA.md`).
4. Sugestão de mudança no app vai como pedido ao Claude Code (linha de trabalho), não como edição direta.
5. Apagar falhas, ajuste básico, atuadores: só o Rafael, carro parado, com o "sim" dele. Codificação, EEPROM e imobilizador:
   nunca.
6. Injeção própria (Speeduino etc., `docs/INJECAO-PROPRIA.md`): só estudo até o Rafael decidir comprar; ajuste de mapa pelo
   celular começa só leitura.
