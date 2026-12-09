# Pesquisa: como ler a central do Gol 2003 1.0 8V (29/11/2026)

Marcação: [Certo] = fonte direta ou conferido; [Provável] = fonte de sistema irmão ou de comunidade; [Palpite] = dedução
sem fonte. **Tudo [Provável] se confirma no primeiro teste** (`PRIMEIRO-TESTE.md`) e esta página é corrigida.

## 1. O carro e a central
| Item | Valor | Fonte |
|---|---|---|
| Carro | VW Gol G3 2003 1.0 8V Special, motor EA111 ("Power"), gasolina | Rafael |
| Central | Magneti Marelli **IAW 4SV** (J537), ex.: `030.906.034.F` (IAW 4SV.AR, Gol 1.0 8V). Confirmar na etiqueta e na leitura de identificação | [Provável] VeRSis, Clube Autoluiz, O Mecânico |
| 4LV × 4SV | 4LV: 1.0 8V até 2002 e 1.0 16V; 4SV: adequação para o 1.0 8V, sensor combinado MAP+temperatura do ar desde 2003; centrais NÃO intercambiáveis (MAP diferente) | [Certo] O Mecânico / Kitscar; manual de reparo de ECU |
| Onde fica a central | Nos pés do passageiro | [Provável] manual de reparo de ECU (pdfcoffee) |
| Acelerador | Eletrônico (E-GAS / drive by wire): 2 potenciômetros no pedal (G79, G185), 2 na borboleta (G187, G188), interruptores de freio e embreagem | [Certo] O Mecânico |
| Luz EPC | Acende ao ligar a ignição e apaga após a partida; acesa = problema no conjunto do acelerador (pedal, interruptores, chicote, central, borboleta). A VW não usa luz de injeção geral nesse sistema | [Certo] O Mecânico; manual VW Polo 4LV |
| Modo de emergência | Grave: central desliga o motor da borboleta, abertura mecânica de ~1.800 rpm | [Certo] O Mecânico |
| Imobilizador | Linha serial do imobilizador (J362) no pino 43 da central, o mesmo fio do conector de diagnóstico | [Certo] pinout 4LV/4SV |
| Painel | Sem computador de bordo nem rede entre módulos; recebe só sinais simples (rotação pino 37). **O app não controla o painel** | [Provável] |

Pinos úteis da central (conector A 81 vias + B 39 vias): 3 linha 30, 4 linha 15, 37 conta-giros, 43 linha K/imobilizador,
48 lâmpada EPC, 54 sensor de velocidade, 55 freio (linha 15), 56 luz de freio, 63 aquecimento da sonda, 64 canister N80,
65 relé da bomba J17, 69 sonda lambda G39, 82 rotação G28, 84/92 borboleta G188/G187, 85 temperatura do ar G42,
86 fase G40, 88/89/96/97 injetores 3/4/1/2, 93 temperatura da água G2, 102/103 bobinas, 106 detonação, 109 MAP G71,
117/118 motor da borboleta [Certo] O Mecânico / Web Automotivo.

## 2. Conector de diagnóstico
- Tomada de 16 pinos, **pino 7 = linha K**, 4 e 5 = massa, 16 = +12 V sempre (mesmo com a chave desligada) [Certo, SAE J1962 / Final OBD].
- No Gol fica na área dos pés do motorista, perto da caixa de fusíveis [Provável: manual do proprietário VW Gol].
  Conferir se **existe metal no pino 7**: sem ele não há comunicação.
- Não deixar o cabo ligado com o carro parado por dias (o pino 16 alimenta o cabo).

## 3. Por que ELM327 não serve e KKL serve
O KW1281 exige que **cada byte** seja confirmado pelo outro lado com o seu complemento; o firmware do ELM327 só faz
pedido/resposta inteiros. O cabo KKL passa a linha K "crua" e o programa fala o protocolo [Certo: Caruspex README;
Pin7; Torko]. No Brasil, o OBD padrão (OBDBr-1/2) chegou a todos os carros só em 2009–2011 (Conama 354/2004) [Certo: DeuPartida].

## 4. Protocolo KW1281 (o mais provável para a 4SV)
Evidência: o manual VW da 4LV (Polo) diz "Data transfer operating mode: **Rapid data transfer**" e liga pelo V.A.G 1551,
endereço 01; esse modo é o KW1281 [Provável]. Caruspex detecta sozinho se é KW1281 ou KWP2000.

**Acordar a central (5 baud)** [Certo: código do OldBoard `Kwp1281.kt`, Caruspex `kwp1281.rs`, kw1281test]:
1. Endereço 0x01 (motor) enviado a **5 bits/s** (200 ms por bit, 7 bits + paridade ímpar, 1 stop), feito ligando e
   desligando o "break" da serial. Erro de tempo acumulado faz a central não acordar (o Caruspex marca o tempo desde
   o início, sem acumular).
2. Troca a serial para **9600 ou 10400 baud** (OldBoard tenta 9600 e depois 10400 para o endereço 01; entre uma
   tentativa e outra espera 2,6 s "para a central descansar").
3. A central manda **0x55** (sincronismo) e **2 bytes-chave**. Sem o bit de paridade: `01 0A` = KW1281;
   `6B`, `0F`, `6D`, `6E` no primeiro, ou `0F`/`8F` no segundo = KWP2000 (regra do Caruspex `protocol_from_key_bytes`).
4. O testador devolve o **complemento do 2º byte-chave** (ex.: 0x8A → 0x75).
5. A central manda os blocos de identificação (texto ASCII, título 0xF6) e espera ACK a cada um.

**Bloco** [Certo: kw1281test `BlockTitle.cs`]: `tamanho, contador, título, dados..., 0x03`. Cada byte (menos o 0x03 final)
é confirmado pelo outro lado com o complemento (`~byte`). O contador sobe 1 a cada bloco. Sem comando, o testador manda
**ACK (0x09)** para manter a sessão (sem isso a central encerra em ~1 s) [Provável].

| Título | Comando | Resposta |
|---|---|---|
| 0x00 | Ler identificação | 0xF6 (texto) |
| 0x04 | Teste de atuadores | 0xF5 |
| 0x05 | Apagar falhas | 0xFC |
| 0x06 | Fim da comunicação | — |
| 0x07 | Ler falhas | 0xFC (3 bytes por falha: código alto, baixo, tipo) |
| 0x09 / 0x0A | ACK / NAK | — |
| 0x10 | Codificação (**proibido** no projeto) | 0xF6 |
| 0x21 / 0x22 / 0x2A | Ler / testar / gravar adaptação (gravar = **proibido** sem plano) | 0xE6 |
| 0x28 | Ajuste básico (grupo) | 0xE7 |
| 0x29 | Ler grupo de valores medidos | 0xE7 (4 trios: fórmula, a, b) |
| 0x2B | Login | 0x09/0xFD |
| 0x12 / 0x11 | Leitura crua / ajuste básico cru | 0xF4 |

**Fórmulas dos valores (fórmula, a, b)** [Certo: Caruspex `decode_measurement`; mesmas do kw1281test]:
0x01 rotação = 0,2·a·b rpm · 0x02 % = 0,002·a·b · 0x04 avanço = |b−127|·0,01·a °APMS · 0x05 temperatura = a·(b−100)·0,1 °C ·
0x06 tensão = 0,001·a·b V · 0x07 velocidade = 0,01·a·b km/h · 0x0F tempo = 0,01·a·b ms · 0x12 pressão = 0,04·a·b mbar ·
0x14 adaptação = a·(b−128)/128 % · 0x15 tensão = 0,001·a·b V · 0x16 tempo = 0,001·a·b ms · 0x17 % = b/256·a ·
0x21 % = 100·b/a (a=0: 100·b/255) · 0x25 padrão de bits = b · 0x10 bits (campo binário) · 0x00 vazio.
Fórmula desconhecida: mostrar `a·256+b` e a fórmula em hexadecimal (não inventar unidade).

## 5. KWP2000 (se a central responder com outros bytes-chave)
ISO 14230 sobre a linha K [Certo: Caruspex `kwp2000.rs`]: sessão `10 89` (diagnóstico VAG), `21 grupo` = ler grupo
(mesmas fórmulas), `18` = ler falhas por estado, `14` = apagar, `1A` = identificação, `3E` = manter vivo, `82` = parar,
`7F` = resposta negativa. Tempos do Caruspex: 1200 ms por byte, eco 600 ms, 5 ms entre bytes.

## 6. Grupos de valores medidos (base: manual VW da Marelli 4LV, Polo 6N)
[Provável para a 4SV do Gol]: o Polo europeu tem 2 sondas e EGR, o Gol 1.0 não tem EGR e deve ter 1 sonda. O primeiro
teste lê os grupos 001 a 010, 030 a 033, 050 a 062 e 099 e anota o que vier. Fonte:
https://workshop-manuals.com/volkswagen/polo-mk3/power_unit/4lv_injection_and_ignition_system/self_diagnosis_v.a.g_inspection_service/measured_value_blocks/

| Grupo | Campos | Normal (motor quente, marcha lenta) |
|---|---|---|
| 001 | rotação · temp. da água · regulação lambda % · 8 bits | 800–900 rpm · 85–110 °C · −15…+15 % · 11111111 |
| 002 | rotação · carga % · tempo de injeção ms · pressão do coletor mbar | carga 10–20 % · 2,0–4,0 ms · 240–420 mbar |
| 003 | rotação · pressão do coletor · borboleta G187 % · avanço | borboleta 0–11 % · avanço 0–10 °APMS |
| 004 | rotação · tensão da central · temp. da água · temp. do ar | 12,0–15,0 V · 80–110 °C · −30…120 °C |
| 005 | rotação · carga · velocidade · modo | 0 km/h · "Idling" |
| 006 | rotação · correção de altitude % · temp. do ar · carga | −30…+5 % |
| 010 | rotação · borboleta · carga · avanço | borboleta > 11 % = refazer a adaptação da borboleta |
| 014–016 | falhas de ignição (total e por cilindro) | 0 |
| 022/023 | retardo por detonação por cilindro | 0 °CA em marcha lenta; até 14 °CA em carga |
| 028 | teste do sensor de detonação | "Sys. OK" (2000–4000 rpm) |
| 030 | estado da sonda (3 bits: regulação ativa, sonda pronta, aquecimento) | 111 |
| 032 | adaptação lambda em carga parcial e em marcha lenta | −10…+10 % (negativo = estava rico; positivo = estava pobre) |
| 033 | tensão da sonda · regulação | oscila 0–1 V; regulação oscilando em torno de 0 |
| 050 | rotação real · prescrita · compressor A/C · modo A/C | prescrita 840–850 rpm |
| 054 | rotação · modo · borboleta G187 · pedal G79 | modos: marcha lenta, carga parcial, plena carga, desaceleração |
| 060 | **adaptação da borboleta**: condição · G188 · passo · resultado | "ADP OK"; passo 0–12; 10–85 % |
| 062 | pedal G185 · pedal G79 · borboleta G188 · borboleta G187 | pedal 0–100 %; borboleta 3–97 % |
| 070 | canister (válvula N80) | "TVV OK" |
| 099 | rotação · temp. da água · regulação lambda · "λ-Reg. ON/OFF" | −10…+10 % |

**Bits do grupo 001 (campo 4)**, da esquerda: 1 água > 80 °C · 2 rotação < 2000 · 3 borboleta fechada · 4 regulação lambda OK ·
5 marcha lenta · 6 compressor do A/C desligado · 7 catalisador quente · 8 nenhuma falha [Provável, manual 4LV].

## 7. Falhas (códigos VAG de 5 dígitos) — base 4LV
O ECU manda o código VAG (ex.: 16955) + o tipo; para os P0: SAE = VAG − 16384, lido como os dígitos do código
(16955 − 16384 = 571 → P0571; 16684 → P0300) [Certo, confere em toda a tabela]. Os 17xxx são os P1 da VW (tabela "17510" do manual, não lida).
Ver a tabela completa de 40 códigos em `falhas-4lv.md`. Mais comuns no Gol:
- **16955 / P0571 interruptor da luz de freio**: no Gol acende a EPC; causa comum = lâmpadas de freio queimadas (pino 56) [Certo: Web Automotivo].
- 16684–16688 / P0300–P0304 falhas de ignição; 16555/16556 mistura pobre/rica; 16501/16502 sensor da água;
  16496/16497 sensor do ar; 16518/16517 sonda; 16705/16706 rotação G28; 16725 fase G40; 16946/16947 tensão da central.
- Falha "SP" (esporádica) costuma ser contato solto [Certo, manual].
- Na família 4BV (Gol/Fox 2004–2005) o comum é o pedal e a borboleta (P0120–P0124, P0220–P0224, P0638, P2111/P2112) [Provável: ReparadorBR].

## 8. Procedimentos
**Teste de atuadores (função 03)**, motor parado e ignição ligada, bateria ≥ 11,5 V; cancela se o motor girar.
Sequência do manual 4LV: motor da borboleta abre e fecha → canister N80 estala → (EGR, não existe no Gol) → relé da bomba
J17 estala e a bomba funciona em intervalos. Avança um por vez com a confirmação [Certo, manual 4LV].

**Ajuste básico da borboleta (função 04, grupo 060)**: ignição ligada, motor parado, consumidores desligados, água quente;
mostra "ADP runs" e termina em "ADP OK" (passos 0–12). Fazer depois de trocar a bateria/central/borboleta ou limpar o corpo
de borboleta. "ADP ERROR" grava falha [Certo, manual 4LV].

**Sem scanner** (Web Automotivo, 4LV/4SV) [Provável]:
- Ajuste básico: motor na temperatura, ligar a ignição sem dar partida, esperar 1 min (ouve-se um estalo nos primeiros 5 s), desligar.
- Auto-adaptação: ignição ligada 30 min → desliga e tira a chave → liga 30 s → desliga 1 min → partida.
- Apagar a EPC: 24 partidas curtas sem pegar, na 25ª ligar e deixar 2 min em marcha lenta, esperar 2 min.
- Ao desligar a bateria: ligar a ignição e esperar 30 s antes da partida (a central se reconhece) [Certo: O Mecânico].

## 9. Valores de referência dos sensores (medição com multímetro; sistemas VW irmãos)
[Provável: tabelas Kitest e Injecont para Marelli 1AVS/1AVB e Bosch MP9 do Gol; a 4SV pode variar]
- Temperatura da água (NTC): 100 °C ≈ 0,5–0,9 V; 80 °C ≈ 0,8–1,3 V; 20 °C ≈ 3,1–3,7 V. Motor quente: 80–90 °C.
- MAP (sensor combinado, terminal 4): marcha lenta quente 0,8–1,5 V; sem vácuo ~3,4 V; 400 mmHg ≈ 1,0–1,3 V.
  Vácuo do coletor em marcha lenta: 400–600 mmHg.
- Sonda lambda: oscila entre 0,1 e 0,9 V com o motor quente (parada = defeito ou mistura errada); aquecimento 4,8–7,2 Ω.
- Borboleta: fechada 0,4–1,1 V; aberta 4–5 V. Alimentação dos sensores: 5 V ± 5 %.
- Marcha lenta prescrita: ~850 rpm (manual 4LV); com o corpo de borboleta desligado sobe para 1.400 rpm [Certo: Web Automotivo].

## 10. Android sem root
- USB host (OTG) no A12: sim [Certo, `pm list features`].
- Biblioteca **usb-serial-for-android** (MIT, mik3y) fala FTDI FT232R, CH340/CH341, CP210x, PL2303 sem root [Certo, README];
  o OldBoard usa a 3.8.1, `setBreak()` para o acordar de 5 baud e `setLatencyTimer(1)` no FTDI [Certo, código].
- Filtro USB do Android (vendor-id): FTDI 1027 (0x0403), CH340 6790 (0x1A86), CP210x 4292, PL2303 1659 [Certo, OldBoard].
- CH340: o autor do kw1281test diz que o break preciso falha no Linux pela camada tty; no Android a biblioteca fala direto
  com o chip, então pode funcionar [Palpite; testar se o cabo vier CH340].

## 11. Programas abertos conferidos (29/11/2026, todos MIT)
| Programa | Versão | Onde | Testado sem cabo |
|---|---|---|---|
| Caruspex (Rust + Tauri 2) | 0.24.0 | github.com/SenseiIssei/Caruspex | `caruspex_cli version`, `ports`, `read --demo`: OK |
| kw1281test (C#) | 1.0.10 | github.com/gmenounos/kw1281test | sem argumento mostra a ajuda: OK |
| OldBoard (Flutter + Kotlin, Android) | 1.2.4 | github.com/supermedmed-hash/OldBoard | APK baixado; permissões: INTERNET, WAKE_LOCK, REQUEST_INSTALL_PACKAGES (atualização própria; desligar nos Ajustes) |
Antivírus (Defender) em `terceiros/`: nenhuma ameaça. Hashes em `terceiros/LEIA-ME.md`.
Fechados/pagos (só referência): Pin7 Diagnostics (€10, motor = kw1281test), K-Line Classic Pro, VCDS-Lite (Windows, grátis com limites).

## 12. O que ainda não se sabe (o primeiro teste responde)
1. Protocolo da 4SV (KW1281 ou KWP2000) e velocidade (9600/10400).
2. Identificação real (número da peça e versão) e quais grupos respondem, com que fórmulas.
3. Se a 4SV tem teste de atuadores e ajuste básico pelo grupo 060 como a 4LV.
4. Se há outros módulos no carro (ABS? painel 17? imobilizador 25: só ler a identificação, nunca mexer).
5. Qual chip veio no cabo.

## Fontes
- O Mecânico, "Sistema dos motores Power da VW": https://omecanico.com.br/sistema-dos-motores-power-da-vw/
- Web Automotivo, ajuste básico 4LV/4SV sem scanner: https://www.webautomotivo.com.br/vw-gol-parati-e-polo-ajuste-basico-dos-sistemas-4lv-e-4sv-sem-scanner/
- Manual VW Polo 4LV (blocos, falhas, atuadores, EPC, V.A.G 1551): https://workshop-manuals.com/volkswagen/polo-mk3/power_unit/4lv_injection_and_ignition_system/
- Manual pago do Gol Power 4LV/4SV (144 p., tabela de valores ideais): https://www.mecanica2000.com.br/produto-detalhe/33/gol-power-10-8v-16v
- VeRSis, 4SV.AR 030.906.034.F: https://www.versis.com.br/bancodecurvas/produto/magneti-marelli-iaw-4sv-ar-030-906-034-f/
- Kitest, tabela de sensores: https://kitest.com.br/pdf/tabelas/tabela-sensores.pdf
- DeuPartida (OBDBr e ELM327): https://deupartida.com/guias/scanner-obd2-bluetooth
- Pin7 Diagnostics (KW1281, pino 7): https://pin7diagnostics.ee/
- Caruspex, kw1281test, OldBoard, usb-serial-for-android: links da seção 11 e https://github.com/mik3y/usb-serial-for-android
