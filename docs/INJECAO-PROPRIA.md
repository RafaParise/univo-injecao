# Injeção programável própria ("a minha FuelTech") — levantamento de 09/12/2026

Pedido do Rafael (09/12/2026): montar a própria injeção programável, do jeito mais barato possível mas com qualidade e
confiável, e um dia rodar o celular "como uma FuelTech" (a tela de ajuste e o painel no A12 ou num mini PC/notebook).
Este documento é o estudo. **Nada aqui foi comprado nem ligado ao carro.** Preços e fatos levam [Certo]/[Provável]/[Palpite]
e a fonte; dólar e impostos de importação mudam: conferir no dia da compra.

## 1. A premissa, corrigida

- Uma FuelTech FT450 (ou qualquer "programável") **substitui** a central original do Gol (Magneti Marelli IAW 4SV). Não é
  um aparelho que se liga ao lado dela. [Certo: FuelTech vende a FT450 como injeção programável completa; fueltech.com.br]
- O cabo KKL 409.1 que o Rafael comprou **não conversa** com FT450, Speeduino nem rusEFI: ele fala o protocolo K-line da
  central original (KW1281). Para a programável a ligação é USB serial, Bluetooth, Wi-Fi ou CAN, conforme a placa. [Certo:
  manuais citados abaixo]
- O celular **não pode ser a central** (nem o mini PC nem o notebook). Quem dispara bico e faísca tem de reagir em
  microssegundos, sem pausa nunca; Android e Linux de PC param processos (memória, calor, bateria, atualização). Se o app
  travar a 100 km/h, o motor apaga. A central é sempre um microcontrolador dedicado; o celular faz o papel da **tela da
  FuelTech**: painel, ajuste dos mapas, registro (log) e alerta. [Certo: é assim em todas as programáveis citadas]
- O cabo KKL continua útil: com o Univo Injeção ele grava os **logs da central original** (rpm, carga, tempo de injeção,
  avanço, lambda), que viram o **mapa-base** da programável. Foi assim que um dono de Tempra fez a dele. [Certo: Garagem
  do Tempra, 24/02/2026, "Usando um adaptador KKL e o Multiecuscan consegui fazer alguns logs na injeção original e usar
  como base pro meu mapa"]

## 2. As três opções reais

| | FT450 (comprada) | Speeduino (código aberto) | rusEFI uaEFI (código aberto) |
|---|---|---|---|
| Preço da central | R$ 3.690 promoção / R$ 4.390 cheio [Certo: fueltech.com.br, consultado em 09/12/2026]; ML R$ 3.960–4.170 [Provável: anúncios] | placa v0.4 montada + Arduino Mega no Brasil R$ 700–1.250 [Provável: anúncio no PR de R$ 1.250 com Bluetooth e driver de passo; revenda CSGTech]; Dropbear V2 pronta US$ 420 [Certo: speeduino.com] | US$ 275; pedido típico (caixa + fios prontos) US$ 425 [Certo: shop.rusefi.com/getting-started] |
| Importação | — | nacional: nenhuma | Remessa Conforme: imposto federal + ICMS, pode passar de +80% [Palpite: regra muda; conferir] |
| Software de ajuste | FTManager (PC) e a própria tela | TunerStudio MS Lite grátis; registrado US$ 69,95 em promoção (US$ 89,95) [Certo: efianalytics.com] | rusEFI tuner grátis ou TunerStudio [Certo: shop.rusefi.com/faq] |
| Celular | FT450 sem Bluetooth/Wi-Fi confirmado; liga por USB e CAN [Provável: manual FT450] | Bluetooth (módulo HC-05) ou USB serial (CH340/16U2); MSDroid e Shadow Dash no Android [Certo: CSGTech FAQ, tunerstudio.com]; Airbear dá Wi-Fi/BLE [Certo: manual Speeduino 08/04/25] | USB; app rusEFI Android (APK fora da Play) [Certo: wiki rusEFI] |
| Sonda larga (wideband) | precisa de condicionador à parte | precisa de condicionador à parte | **controlador LSU 4.9 já na placa** [Certo: rusefi.com] |
| Suporte | loja e oficinas no Brasil | comunidade brasileira grande, revendas | comunidade (Discord/fórum), em inglês |
| Protocolo aberto para o NOSSO app | não publicado [Provável] | **publicado** (comandos `A`, `n`, `r`) [Certo: wiki.speeduino.com Interface_Protocol e Secondary_Serial_IO] | aberto (TunerStudio .ini + código no GitHub) [Certo] |

## 3. Recomendação (mais barata com qualidade e confiança)

**Speeduino v0.4 comprada MONTADA e testada (não soldar SMD em casa), em adaptador "liga-e-usa" dentro de uma carcaça de
central 4SV usada, mantendo o chicote e os sensores originais, com a 4SV original guardada para voltar em 5 minutos.**

Por quê:
1. É a mais barata que dá para montar com peça e ajuda no Brasil; o protocolo é aberto, então o **Univo Injeção pode virar
   a tela "FuelTech"** dela (ver §5). [Certo: protocolo publicado]
2. A carcaça usada da 4SV (achada por ~R$ 50 no ML pelo dono do Tempra [Provável]) deixa o conector original: tirar a
   Speeduino e pôr a 4SV de volta é trocar a caixa. Isso é o que dá **confiança**: nunca fica a pé.
3. Montada por máquina (as placas v0.4.3c vendidas prontas são montadas por robô [Provável: anúncio sparkefi]) evita o
   maior defeito das caseiras: solda ruim.
- Quando o orçamento permitir: a uaEFI é a de **melhor qualidade por real** (controlador da sonda larga, sensor de
  detonação e driver de borboleta na placa, firmware com testes automáticos), mas importada fica perto de uma FT450
  [Palpite: US$ 425 + frete + impostos].

## 4. O que o Gol 2003 1.0 EA111 (Marelli 4SV) pede [Provável: a conferir no carro e no esquema elétrico antes de comprar]

| Item | No Gol | O que a Speeduino precisa |
|---|---|---|
| Rotação | roda fônica 60-2 no virabrequim, sensor indutivo (VR) | condicionador VR (MAX9926) — 60-2 é suportado [Certo: manual Speeduino] |
| Fase | não tem sensor de fase | sem fase: injeção semissequencial (bicos em pares) e centelha perdida (wasted spark) — funciona sem fase [Certo: manual] |
| Ignição | bobina dupla sem ignitor (a 4SV comanda a corrente) | **ignitor de 2 canais** externo; ligar bobina "burra" direto queima a placa [Certo: manual, "Do NOT attach dumb coils without an igniter"] |
| Marcha lenta | motor de passo no corpo de borboleta | driver DRV8825 (opcional na v0.4) [Certo: manual] |
| Sensores | MAP+temperatura do ar, borboleta (TPS), temperatura da água, sonda lambda estreita | os originais servem, calibrando no TunerStudio [Provável: CSGTech FAQ] |
| Imobilizador | integrado à 4SV | a programável **não** tem: o carro perde essa proteção contra furto [Provável]; pensar em corta-corrente |
| Combustível | gasolina (2003 não é flex) | mapa de gasolina |

## 5. Lista de compras e custo estimado (caminho recomendado)

| Peça | Preço | Certeza |
|---|---|---|
| Speeduino v0.4 montada + Arduino Mega + condicionador VR + DRV8825 + Bluetooth | R$ 700–1.250 | [Provável: anúncios BR] |
| Ignitor 2 canais | R$ 80–150 | [Palpite] |
| Sonda larga Bosch LSU 4.9 + condicionador (ou só para o acerto, emprestada) | R$ 600–1.000 | [Palpite] |
| Carcaça/conector da 4SV usada, fios automotivos, terminais, fusível, relé | R$ 250–450 | [Palpite] |
| TunerStudio registrado (opcional; o Lite é grátis) | US$ 69,95 | [Certo: efianalytics, promoção] |
| **Total sem acerto** | **≈ R$ 1.700–3.000** | [Palpite] |
| Acerto em dinamômetro por profissional (opcional, recomendado na 1ª vez) | R$ 500–1.500 | [Palpite] |

FT450 comparável: R$ 3.690 a 4.390 só a central, sem chicote, sonda larga nem acerto [Certo: preço do site].

## 6. "Rodar no celular como FuelTech" — o que o Univo Injeção ganharia

Já existe no app: driver USB do FTDI em Rust (usbfs), tela pixel art, telemetria, voz, Cuidados. Para falar com a
Speeduino falta:
1. **Driver USB serial do Arduino** (CH340 ou ATmega16U2/CDC-ACM) em Rust, igual ao do FTDI; ou Bluetooth serial (SPP) por
   JNI. Velocidade 115200 [Certo: manual Speeduino].
2. **Leitura ao vivo**: comando `n` (ou `r` com deslocamento) devolve rpm, MAP, temperaturas, TPS, lambda, avanço, tempo de
   injeção, correções, pressões de óleo e combustível (se houver sensor) [Certo: wiki Interface_Protocol]. Isso alimenta o
   mesmo painel, a mesma telemetria e as mesmas IAs.
3. **Ajuste de mapas** (VE, ignição, AFR alvo, partida a frio) com trava: só com carro parado ou em bancada, cópia do mapa
   antes, limites de avanço e de mistura, "sim" do Rafael na tela, desfazer. Começa **só leitura**.
4. **Bancada antes do carro**: simulador de roda fônica (Ardu-Stim, código aberto) num segundo Arduino para testar tudo em
   casa [Provável: ferramenta citada pela comunidade Speeduino].
5. Mini PC/notebook: o TunerStudio roda em Windows, Mac e Linux, até num Raspberry Pi [Certo: speeduino.com/interface];
   no PC do Rafael (Bazzite) roda como app Java.

## 7. Riscos que precisam estar ditos

- Mapa errado = detonação = pistão furado. O primeiro acerto com sonda larga e, de preferência, profissional. [Certo:
  TCC Etec 2024 cita pré-detonação e danos graves]
- Aterramento ruim é a causa nº 1 de falha nas caseiras ("faz direito os aterramentos") [Provável: r/gearheadsBR 25/09/2026].
- Seguro e vistoria: trocar a central muda característica do veículo; a seguradora pode negar sinistro e a regra de
  emissões (PROCONVE) vale [Palpite: não verifiquei a norma; conferir antes de rodar na rua].
- Perde o imobilizador original (§4).
- Custo de projeto acadêmico completo (motor em bancada) chegou a R$ 4.564 [Certo: TCC Etec Basilides de Godoy 2024] —
  bancada custa mais que o carro pronto.

## 8. Ordem sugerida (quando o Rafael decidir)

1. Cabo KKL chega (17–28/12): Univo Injeção lê a 4SV e grava logs reais por algumas semanas (mapa-base).
2. Comprar só a Speeduino montada + Arduino Ardu-Stim e montar na **bancada** (sem carro); o Univo Injeção ganha o driver
   CH340 e a leitura `n`.
3. Adaptador na carcaça 4SV, ignitor, sonda larga; primeira partida com a 4SV no banco do carona para voltar.
4. Acerto; só depois o ajuste de mapas pelo celular.

Fontes: fueltech.com.br (FT450); speeduino.com/shop e Speeduino_manual.pdf (08/04/25); wiki.speeduino.com
(Interface_Protocol, Secondary_Serial_IO_interface); shop.rusefi.com (uaEFI, getting-started, faq); rusefi.com;
github.com/rusefi/rusefi/wiki/rusEFI-Android; efianalytics.com (preços TunerStudio); tunerstudio.com (Shadow Dash, edições);
csgtechbr.lojavirtualnuvem.com.br/faq; garagemdotempra.com.br/2026/02/injecao-programavel-speeduino.html;
reddit.com/r/gearheadsBR (24/09/2026); ric.cps.sp.gov.br (TCC Etec 2024, injeção programável).
