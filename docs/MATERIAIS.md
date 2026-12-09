# Materiais (registrado em 29/11/2026)

## O que o Rafael passou
| Item | Link | Observação |
|---|---|---|
| Cabo KKL 409.1 (Mimilon) | https://mimilon.com.br/produto/vag-4091-kkl-obd2-ferramenta-de-diagnostico-automotivo-com-cabo-usb-ftdi-ch340t-ft232rl3094497?image=0 | A página tem DUAS variações: **CH340T** (vem marcada) e **FTDI FT232RL**. A certa é a FTDI. Vem da China (frete e impostos incluídos, ~R$ 131 em 29/11). |
| Compra no Mercado Livre | https://myaccount.mercadolivre.com.br/post-purchase/my-purchases/2000015946719493/status?packId=2000015946719501&orderId=2000019431431460 | Página da conta do Rafael (só abre logado). O Claude não leu: o item e o chip ficam para conferir quando chegar. |
| Hub Ugreen CM512 6 em 1 (já tem) | ficha: https://www.oficinadosbits.com.br/produto/hub-usb-c-3-portas-usb-3-0-hdmi-rj45-ugreen-cm512/ | 3× USB-A 3.0, 1× USB-C PD 100 W, RJ45, HDMI 4K30. Substitui o adaptador OTG [Certo pela ficha]. |

O A12 aceita OTG: `pm list features` mostra `android.hardware.usb.host` [Certo, conferido no aparelho em 29/11].

## Ligação
Celular A12 (USB-C) → hub CM512 → cabo KKL (USB-A) → conector de diagnóstico do Gol (16 pinos, pino 7 = linha K).
Com um carregador USB-C no PD do hub, o celular carrega durante a leitura. Se o app perder o cabo ao ligar ou
desligar o carregador, reconectar o hub (alguns celulares reiniciam o USB nessa troca) [Provável].

## Conferir quando o cabo chegar (antes do carro)
1. **Qual chip veio.** No PC: `pwsh -File ferramentas\identificar_cabo.ps1` com o cabo no USB (sem o carro).
   - `VID_0403` (`PID_6001`) = **FTDI** → tudo funciona (OldBoard, Caruspex, kw1281test, app futuro).
   - `VID_1A86` (`PID_7523`) = **CH340** → no PC funciona com o Caruspex/kw1281test no Windows; no celular só
     o OldBoard aceita CH340 (no filtro USB dele); o app futuro trata (ver BLUEPRINT, "CH340").
   - Chip "FTDI" falso também mostra `VID_0403`: no Android costuma funcionar (o problema das cópias é o
     driver do Windows) [Provável].
2. **Autoteste do cabo** (sem o carro): `terceiros\caruspex\caruspex_cli.exe kklcheck --port COMx` (a porta
   nova que aparecer em `caruspex_cli.exe ports`). Passa = o cabo troca de velocidade e marca os 200 ms por bit
   do "acordar" da central.

## Descartado (não comprar)
- ELM327 (Bluetooth/Wi-Fi/USB de R$ 30): não fala o KW1281 da VW (cada byte tem de ser confirmado) [Certo:
  Caruspex, Pin7, Torko]. Só serve em carro com OBD padrão (no Brasil, 2009–2011 em diante).
- Cabos que não dizem o chip, ou só CH340, para uso no celular com apps que exigem FTDI.
