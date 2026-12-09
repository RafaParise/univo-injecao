# Tabela de falhas VAG → SAE P0 (manual VW Polo 6N, Marelli 4LV)

Fonte: https://workshop-manuals.com/volkswagen/polo-mk3/power_unit/4lv_injection_and_ignition_system/self_diagnosis_v.a.g_inspection_service/fault_table_from_v.a.g_code_16486/sae_p0_codes/
(lido em 29/11/2026). [Provável] para a 4SV do Gol: o Gol 1.0 não tem EGR (16785/16786 não devem aparecer).
"Luz" = o manual marca que acende a luz de emissões (no Gol a luz do painel é a EPC). Corrigir/ampliar com a leitura real.

| VAG | SAE | Descrição | Luz | O que verificar |
|---|---|---|---|---|
| 16496 | P0112 | Sensor de temperatura do ar G42: sinal baixo | sim | sensor e fiação |
| 16497 | P0113 | Sensor G42: sinal alto | sim | sensor e fiação |
| 16500 | P0116 | Sensor de temperatura da água: sinal implausível | sim | sensor |
| 16501 | P0117 | Sensor da água: sinal baixo | sim | termostato, sensor |
| 16502 | P0118 | Sensor da água: sinal alto | sim | sensor, fiação |
| 16517 | P0133 | Sonda lambda (antes do catalisador): resposta lenta | sim | sonda e regulação lambda |
| 16518 | P0134 | Sonda (antes): sem atividade | sim | sonda, aquecimento, fiação |
| 16520 | P0136 | Sonda (depois do catalisador): falha elétrica | sim | aquecimento da sonda |
| 16521 | P0137 | Sonda (depois): tensão baixa | sim | sonda |
| 16522 | P0138 | Sonda (depois): tensão alta | sim | aquecimento da sonda |
| 16524 | P0140 | Sonda (depois): sem atividade | sim | sonda |
| 16555 | P0171 | Mistura pobre demais | sim | pressão de combustível, injetores, bomba, entrada falsa de ar, mangueiras de vácuo, sonda |
| 16556 | P0172 | Mistura rica demais | sim | pressão de combustível, injetores, válvula do canister N80, sonda |
| 16684 | P0300 | Falha de ignição detectada | sim | injetores, velas, cabos, bobina |
| 16685 | P0301 | Falha de ignição cilindro 1 | sim | velas e cabos |
| 16686 | P0302 | Falha de ignição cilindro 2 | sim | bobina (transformador) |
| 16687 | P0303 | Falha de ignição cilindro 3 | sim | reconhecimento de falhas |
| 16688 | P0304 | Falha de ignição cilindro 4 | sim | — |
| 16705 | P0321 | Sensor de rotação G28: implausível | não | sensor, roda fônica |
| 16706 | P0322 | Sensor de rotação G28: sem sinal | não | sensor, fiação |
| 16709 | P0325 | Sensor de detonação G61: falha elétrica | não | sensor, torque de aperto |
| 16710 | P0326 | Sensor de detonação: implausível | não | sensor; grupo 028 |
| 16711 | P0327 | Sensor de detonação: sinal baixo | não | sensor |
| 16712 | P0328 | Sensor de detonação: sinal alto | sim | sensor |
| 16725 | P0341 | Sensor de fase G40: implausível | sim | sensor Hall |
| 16726 | P0342 | Sensor de fase: sinal baixo | sim | sensor |
| 16727 | P0343 | Sensor de fase: sinal alto | sim | sensor |
| 16785 | P0401 | EGR: vazão insuficiente (não existe no Gol 1.0) | sim | — |
| 16786 | P0402 | EGR: vazão excessiva (não existe no Gol 1.0) | sim | — |
| 16804 | P0420 | Catalisador: eficiência baixa | sim | sondas, vazamentos, catalisador |
| 16825 | P0441 | Respiro do tanque (canister): vazão com falha | sim | válvula N80, mangueiras |
| 16845 | P0461 | Sinal do nível de combustível implausível | sim | sensor de nível |
| 16885 | P0501 | Sinal de velocidade implausível | sim | sensor de velocidade (pino 54) |
| 16916 | P0532 | Sensor de pressão do A/C: sinal baixo | não | G65 |
| 16917 | P0533 | Sensor de pressão do A/C: sinal alto | não | G65 |
| 16946 | P0562 | Tensão da central baixa | não | bateria, alternador, massas |
| 16947 | P0563 | Tensão da central alta | não | regulador do alternador |
| 16955 | P0571 | Interruptor da luz de freio: implausível | não* | **lâmpadas de freio queimadas** (pino 56), interruptor do pedal |
| 16988 | P0604 | Central com defeito | sim | central J537 |
| 16989 | P0605 | Central com defeito | sim | central J537 |

\* No Gol 4LV/4SV, 16955 acende a EPC (Web Automotivo). Falha "SP" = esporádica (contato solto). Apagar a memória só
depois de corrigir e anotar (o app guarda a leitura antes de apagar).
