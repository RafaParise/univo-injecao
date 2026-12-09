# Primeiro teste: o dia em que o cabo chegar

Objetivo: descobrir **qual protocolo a central fala, a que velocidade, quais grupos responde e quais falhas tem**, só
lendo. Com isso o Claude preenche a PESQUISA §12 e começa a fase F1 do BLUEPRINT.
Tudo aqui é leitura; apagar falha ou fazer ajuste fica para depois, com o seu "sim".

## Parte 1 — no PC, sem o carro (5 minutos)
1. Ligue o cabo no USB do PC.
2. `pwsh -File C:\Projetos\carro-diag\ferramentas\identificar_cabo.ps1`
   Mostra o chip (FTDI = certo; CH340 = funciona no PC, no celular só alguns apps) e a porta (ex.: COM7).
3. `C:\Projetos\carro-diag\terceiros\caruspex\caruspex_cli.exe kklcheck --port COM7`
   Testa o cabo: trocar de velocidade e o "acordar" de 200 ms por bit. Precisa dar `[ok]` nas três linhas.

## Parte 2A — no carro, pelo celular (sem notebook)
1. Instalar o OldBoard (já baixado e conferido): com o celular no cabo USB do PC,
   `adb -s SERIAL0001 install C:\Projetos\carro-diag\terceiros\oldboard\OldBoard-release.apk`
   (ou pedir ao Claude). No app: Ajustes → desligar a atualização automática.
2. No carro: chave na posição de ignição (painel aceso), **motor desligado**.
3. Celular → hub CM512 → cabo → conector embaixo do painel, lado do motorista (perto da caixa de fusíveis).
   Confira antes que existe o pino 7 no conector.
4. Abra o OldBoard, aceite a permissão de USB, conecte. Ele só fala KW1281: se conectar, já sabemos o protocolo.
5. Leia as falhas e use "exportar o relatório de diagnóstico" (1 toque). Os números do painel podem vir com o nome errado
   (ele foi calibrado num Audi); o que importa agora é conectar e o relatório.
6. Mande o relatório ao PC (ou deixe o celular no cabo do PC que o Claude puxa).

## Parte 2B — no carro, com um notebook (o teste mais completo)
1. Ignição ligada, motor desligado, cabo no conector e no notebook.
2. `pwsh -File C:\Projetos\carro-diag\ferramentas\primeiro_teste.ps1 -Porta COM7`
   Ele tenta 9600 e 10400 baud, grava a identificação, o protocolo (KW 1281 ou KW 2xxx), os bytes-chave, as falhas e os
   grupos 1, 2, 3, 4, 5, 6, 10, 30, 32, 33, 50, 54, 60, 62 e 99 em `leituras\AAAA-MM-DD_HHMM\`.
   Só roda comandos de leitura (lista fechada no script) e só com o kw1281test conferido pelo hash.
3. Ligue o motor (carro parado, freio de mão) e rode de novo com `-Grupos 1,2,3,4,30,32,33,50`: são os valores de marcha lenta.
4. Opcional: `terceiros\caruspex\caruspex.exe` (interface) → VW/Audi pelo cabo KKL → escanear: ele mostra o protocolo
   detectado e os módulos que respondem (motor, talvez ABS/painel). Não use as funções de adaptação.

## Se não conectar
| Sintoma | O que fazer |
|---|---|
| "Unable to open port" | porta errada: `caruspex_cli.exe ports` e use a COM nova |
| "Controller did not wake up" | ignição ligada? pino 7 existe? cabo firme? tente `-Baud 10400`; rádio paralelo na linha K pode atrapalhar |
| Conecta e cai | bateria fraca (≥ 11,5 V), chip falso: anote a mensagem |
| Nada no celular | permissão de USB negada (reconecte o hub e aceite); OldBoard não fala KWP2000 → use o notebook |

## O que mandar ao Claude
A pasta `leituras\...` (ou o relatório do OldBoard) e uma foto da etiqueta da central (nos pés do passageiro), se der.
