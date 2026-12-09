# Blueprint do app carro-diag (29/11/2026, só o plano: o app ainda não existe)

Objetivo: o Rafael liga o celular no Gol (cabo KKL pelo hub) e o app mostra, em português simples, **o que o carro
tem, o que está normal e o que fazer**, com leituras ao vivo e testes que só rodam com o "sim" dele. Os dois Univo
pedem leituras e explicam os resultados; só o Rafael aprova o que escreve na central.

## 1. Decisões
| Decisão | Escolha | Por quê |
|---|---|---|
| Linguagem do núcleo | **Rust** (crate `carro-kline`) | O Rafael já usa (Ordoc); o Caruspex (MIT) tem KW1281/KWP2000 em Rust com testes contra central simulada para reaproveitar |
| Tela | **Tauri 2 + Leptos (WASM)**, igual ao Ordoc | Zero Node; mesma base que já compila no A12; Windows e Android com o mesmo código |
| USB no Android | Plugin Kotlin com **usb-serial-for-android** (MIT) | Sem root; FTDI, CH340, CP210x, PL2303; `setBreak` e `setLatencyTimer(1)` já provados no OldBoard |
| USB no Windows | crate `serialport` (como o Caruspex) | O mesmo núcleo vira a linha de comando `carro-diag-cli` do univo-windows |
| Banco | SQLite local (leituras, falhas, trajetos) | Nada de aluno; o GPS é pessoal: fica no aparelho, gravação desligada por padrão |
| Conhecimento | `conhecimento/4sv.json` (grupos, faixas, falhas, regras) | Um só arquivo para o app, os testes e os Univo |
| Licenças | MIT de Caruspex, kw1281test, OldBoard e usb-serial-for-android mantidas em `TERCEIROS.md` | Exigência da MIT |

## 2. Arquitetura
```
celular A12 ── hub CM512 ── cabo KKL (FTDI) ── pino 7 (linha K) ── central Marelli 4SV (endereço 01)

crates/
  carro-kline       transporte + KW1281 + KWP2000 (porte do Caruspex): acordar 5 baud, bytes-chave, blocos com
                    complemento, ACK de manter viva, ler identificação/falhas/grupos, apagar falhas, ajuste básico,
                    teste de atuadores. Trait Linha { abrir, velocidade, break, escrever, ler(timeout), latência }
  carro-dados       fórmulas (tabela da PESQUISA §4), falhas VAG→SAE→português, faixas normais por grupo
  carro-diagnostico regras: leitura + faixas → achados ("normal", "atenção", "verificar X") com fonte e certeza
  carro-simulador   central 4SV simulada byte a byte (testes e modo demonstração) + repetição de sessão gravada
  carro-cli         Windows/Linux: `carro-diag-cli ler | grupos 1,2,3 | falhas | relatorio --json` (só leitura)
src-tauri/          host Tauri 2; plugin `usb-kline` (Kotlin) no Android; comandos #[tauri::command] finos
crates/carro-ui     Leptos: telas abaixo
conhecimento/4sv.json
```
Transportes da trait `Linha`: `UsbAndroid` (JNI → Kotlin), `SerialWindows` (`serialport`), `Simulada` e `Gravada`
(repete os bytes de uma sessão real, para testar sem o carro).

## 3. Sessão KW1281 (o que o núcleo faz)
1. Abre a linha (FTDI: latência 1 ms), espera 300 ms de linha em repouso.
2. Acorda o endereço 01 a 5 baud pelo break (tempo marcado desde o início, sem acumular erro).
3. Tenta 9600 e depois 10400; espera 2,6 s entre tentativas; até 3 rodadas.
4. Lê 0x55 + bytes-chave → decide KW1281 ou KWP2000; responde o complemento.
5. KW1281: recebe a identificação (blocos 0xF6) com ACK; mantém a sessão com ACK a cada ≤ 500 ms sem comando.
6. Comandos em fila, um de cada vez; cada resposta conferida (título esperado, contador, complemento).
7. Fim: bloco 0x06; cabo solto ou 3 tempos esgotados → "conexão perdida", tenta reacordar uma vez.
Tudo vai a um registro de bytes (`modo técnico`) que pode ser salvo como sessão `Gravada`.

## 4. Telas (poucos toques; regras de tela do Ordoc: sem jargão, alvo ≥ 48 px, cor + ícone + texto)
1. **Início**: três luzes em linha: Cabo (achado/sem permissão/sem cabo) · Carro (ignição? pino 7 respondeu?) · Central
   (Marelli 4SV, número da peça). Um botão: **"Ver como está o carro"**.
2. **Saúde**: lista de falhas em português com "o que fazer" e certeza; leitura do grupo 001 resumida ("motor quente,
   marcha lenta 850 rpm, mistura certa"). Botão "Apagar falhas" (pede "sim"; antes guarda a leitura).
3. **Painel ao vivo**: rotação, velocidade, temperatura da água, bateria, sonda lambda, borboleta e pedal, avanço;
   cor por faixa (azul baixo · verde normal · vermelho alto). Uso pelo passageiro ou com o carro parado.
4. **Testes** (só parado): teste de atuadores passo a passo ("ouça o estalo do canister... ouviu?"), ajuste básico da
   borboleta (grupo 060 até "ADP OK"), conferência da EPC. Cada um com pré-requisitos checados pelo app
   (motor desligado, bateria ≥ 11,5 V lida no grupo 004, água quente quando pedido).
5. **Trajeto**: gravar grupos 001/002/004 + GPS opcional; resumo mín/máx (como o OldBoard); exportar CSV.
6. **Relatório**: PDF/Markdown com identificação, falhas, leituras e achados; Compartilhar (Drive/WhatsApp é escolha dele).
7. **Ajustes > Modo técnico**: explorador de grupos 000–255, bytes crus da linha K, salvar sessão gravada, teste do cabo
   (troca de velocidade e tempo do break medido, como o `kklcheck` do Caruspex).

## 5. Segurança (três níveis, nada fora deles)
| Nível | Ações | Quem pode |
|---|---|---|
| Ler | identificação, falhas, grupos, estado, relatório | o app e os dois Univo, a qualquer momento com o cabo ligado |
| Escrever com "sim" | apagar falhas, ajuste básico (04), teste de atuadores (03), teste de adaptação | só o Rafael na tela do celular, carro parado; o app confere os pré-requisitos e registra |
| Proibido | codificação (0x10), gravar adaptação (0x2A) sem plano escrito, EEPROM/flash, login, imobilizador (25), SKC | ninguém; o núcleo nem expõe esses comandos |

## 6. Ponte com os Univo
- **univo-android (Qwen no Termux)**: pede por Intent explícito
  `am broadcast -n com.rafael.carrodiag/.PonteUnivo --es pedido '{"id":"...","acao":"ler_falhas"}'`.
  Ações: `estado`, `ler_falhas`, `ler_grupos` (lista), `resumo`, `relatorio`, `pedir_teste` (só abre a tela de
  confirmação; quem toca "sim" é o Rafael). Resposta em `Documents/carro-diag/respostas/<id>.json` (pasta pública que o
  Termux lê). Sem rede, sem porta aberta.
- **univo-windows (Hermes)**: `carro-diag-cli` com o cabo no notebook, só comandos de leitura (liberados no registro
  `projetos.py`). Explica com `conhecimento/4sv.json` e as regras de `carro-diagnostico`, marcando [Certo]/[Provável].
- Contrato `PedidoCarro`/`RespostaCarro` versionado (`v1`), com `certeza` em cada achado e `fonte`.
- O que os Univo produzem entra no diário de contas (`contas.py`) e o Claude revisa.

## 7. Diagnóstico assistido (regras iniciais, revisar com dados reais)
| Sinal | Achado | Verificar | Certeza |
|---|---|---|---|
| 16955 + EPC acesa | interruptor/luz de freio | lâmpadas de freio, interruptor do pedal | Certo (Web Automotivo) |
| grupo 001 lambda > +10 % ou 032 > +10 % | mistura pobre corrigida | entrada falsa de ar, mangueiras, pressão de combustível | Provável |
| lambda < −10 % | mistura rica | injetor pingando, canister N80, pressão alta | Provável |
| grupo 033 parado em ~0,45 V | sonda sem sinal | sonda, aquecimento (grupo 030 bit 3) | Provável |
| grupo 004 tensão < 12,5 V com motor ligado | carga fraca | alternador, correia, bateria | Provável |
| água não passa de 80 °C após 15 min | termostato aberto | termostato, sensor | Provável |
| grupo 002 pressão do coletor > 420 mbar em marcha lenta | vácuo baixo | entrada de ar, ponto, compressão | Provável |
| grupo 010 borboleta > 11 % em marcha lenta | borboleta suja/desadaptada | limpar e fazer o ajuste básico 060 | Certo (manual 4LV) |
| grupos 014–016 falhas > 0 | falha de ignição | vela, cabo, bobina, injetor do cilindro | Certo (manual) |

## 8. Testes
- Unidade: fórmulas (todas da tabela), bytes-chave, complemento, montagem/leitura de blocos, VAG→SAE.
- Contra a central simulada (porte de `Caruspex/crates/caruspex-protocols/tests/common`): sessão inteira, cabo que cai,
  central que demora, resposta negativa, byte com complemento errado.
- Sessão real gravada no primeiro teste vira teste de regressão (`Gravada`).
- No A12: teste do cabo (tempo do break medido no celular), depois o carro: identificação, falhas, grupos 001–006.
- Aceite: ler identificação + falhas + grupos 001/002/004 em < 15 s depois de ligar a ignição, sem travar a tela,
  e reconectar sozinho uma vez se o cabo soltar.

## 9. Fases
| Fase | Entrega | Depende de |
|---|---|---|
| F0 | Primeiro teste no PC com Caruspex/kw1281test; preencher a PESQUISA §12 | o cabo chegar |
| F1 | `carro-kline` + `carro-dados` + simulador + `carro-diag-cli` (Windows) | F0 |
| F2 | App Android: Início + Saúde (só leitura) | F1 |
| F3 | Painel ao vivo + Trajeto + Relatório | F2 |
| F4 | Testes com "sim" (atuadores, ajuste básico, apagar falhas) | F2 + leitura real dos grupos 060/062 |
| F5 | Ponte com os Univo (Intent + CLI) | F2 |

## 10. Riscos
| Risco | Plano |
|---|---|
| A 4SV fala outra coisa (nem KW1281 nem KWP2000) | registrar os bytes-chave reais; scanner de oficina (Napro, Raven, Kaptor) só como referência |
| Break impreciso no Android | medir no celular (tela Teste do cabo); se falhar, acordar com "byte a 5 baud" do FTDI ou só usar o PC |
| Cabo CH340 ou FTDI falso | `identificar_cabo.ps1`; usb-serial-for-android aceita CH340; testar o break |
| Hub/OTG perde o cabo ao trocar o carregador | reconexão automática + aviso "reconecte o hub" |
| Leitura no trânsito distrai | Painel só para passageiro/parado; gravação só começa parada |
