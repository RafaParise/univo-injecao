# Build log do Univo Injeção

| tela | data | estado | falta | mais difícil que o esperado |
| --- | --- | --- | --- | --- |
| núcleo (linha K, KW1281) | 2026-12-08 | feito (simulador) | driver FTDI por usbfs; reconectar sozinho | eco do cabo de um fio: erro de eco era engolido pelas novas tentativas (corrigido, teste) |
| S01 Início | 2026-12-08 | parcial | cabo real (CONECTAR mostra aviso); aviso do chip do cabo; permissão USB | densidade do A12 vinha 1 em vez de 2: escala pela altura da janela |
| S02 Painel | 2026-12-08 | parcial | todos os grupos da 4SV; consumo; trajeto; zerar de verdade | barra de navegação do Android cobria a tela: desenho só na área útil (content_rect) |
| S03 Saúde | 2026-12-08 | parcial | achados em português; apagar falhas com "sim" (F4); reler todos os sensores | — |
| S04 Ajustes | — | não feito | vazão do bico, tanque, faixas | — |
| S05 Tanque cheio | — | não feito | — | — |
| S06 Personalizar painel | — | não feito | — | — |

Simulador: o grupo 002 mandava o coletor como 20 mbar (bytes errados); corrigido para 320 mbar e grupo 005 incluído.
Fotos no A12: `replica/clone-screens/A12-*.png` (fora do git: são do aparelho; as do PC são geradas por `cargo run --example foto`).

## 09/12/2026 — passos 1 a 7 (pedido do Rafael)
| tela | estado | falta | mais difícil que o esperado |
| --- | --- | --- | --- |
| S07 Roteiro | feito (conferido no A12 até "Resultado") | testar com o carro real | simulação sempre ligada travava a etapa 1: cenário com tempo (desligado → esquenta → marcha lenta → 2000 rpm) |
| S08 Sensores | feito (22 grupos, páginas, progresso) | nomes dos campos além dos grupos 1–6/10/99 | — |
| S09 Dirigir | feito (velocidade, rotação, água, consumo, alerta grande + voz do Android por JNI) | ouvir a voz no carro | — |
| S10 Relatório | feito (tela + arquivo em files/relatorios) | semana e mês | — |
| Painel | consumo L/h e L/100 km pelo tempo de injeção, trajeto e ZERAR de verdade | calibrar a vazão no tanque cheio (S05) | botão cobria a linha do trajeto |
| Telemetria | offline: files/telemetria/*.jsonl; PC: médias por minuto em files/spool (pasta nova no univo-telemetria bd361d2) | ver o coletor importar com dado REAL | **a simulação gravava na telemetria (dado falso para as IAs): agora só o cabo grava; teste** |

## 09/12/2026 ~00:20 — "termine as implementações"
| item | estado | como foi conferido |
| --- | --- | --- |
| S04 Ajustes + S05 tanque cheio | feito: teclado numérico em pixel art, calibração (fator = bomba/contados, só com ≥ 5 L, limite 0,5–2), capacidade do tanque, autonomia no Painel e no Dirigir; ajustes em files/ajustes.txt; litros do tanque só contam com o CARRO | testes (Ajustes, teclado) + foto no A12 (digitou 33,5; CANCELAR não marcou nada) |
| Voz | feito: TESTAR A VOZ e liga/desliga; avisos só com a voz ligada | log do Android: Google TTS sintetizou pt-BR e o áudio tocou; o Rafael ouviu |
| PC importando | feito | linha de teste (chave teste.pipeline_carro) entrou no tel.db em ~100 s e foi APAGADA do banco e do celular |
| Prevenção | +2 testes (motor que não esquenta; marcha lenta instável e vácuo baixo) | 20 testes no app |
| Cuidados (S11) | feito: 14 itens, hodômetro, FEITO HOJE, uso severo, spool para as IAs | foto no A12; teste apagado |
