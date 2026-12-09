# Recon map: OldBoard (Android)

Scope: o app inteiro (é pequeno): painel ao vivo do computador de bordo, diagnóstico (falhas, ajuste da borboleta,
explorador de grupos, registro) e ajustes, pela linha K (KW1281) com cabo KKL FTDI.
For: o Rafael, no Gol 2003 1.0 8V Special (motor EA111, central Magneti Marelli IAW 4SV), Galaxy A12 deitado, hub
Ugreen CM512. Uso próprio; o app novo se chama **Univo Injeção** (ver "Nome").
Date: 2026-12-08

## Nome (pedido do Rafael: "univo-ecu, revise um nome que fale a verdade")
"ECU" (Engine Control Unit) é a central eletrônica do motor; o app não é a central, ele **lê e diagnostica** a central da
injeção pela tomada de diagnóstico. Nome escolhido: **Univo Injeção** (rótulo na tela), pacote `br.univo.injecao`,
projeto segue na pasta `~/Projetos/carro-diag` (já registrada nos Univo). Diz o que faz em português, sem sigla.

## Sources

| # | source | URL | notes |
| --- | --- | --- | --- |
| 1 | README (público) | https://github.com/supermedmed-hash/OldBoard | funções, tabela de centrais, arquitetura, aviso |
| 2 | notas das versões v1.0.0 a v1.2.4 | https://github.com/supermedmed-hash/OldBoard/releases | o "changelog": tudo que já quebrou e foi consertado |
| 3 | issues / PRs / discussões | https://github.com/supermedmed-hash/OldBoard/issues | **0 issues, 0 PRs, discussões desligadas** (08/12/2026) |
| 4 | o app instalado no A12 do Rafael (APK v1.2.4, SHA-256 conferido em `terceiros/LEIA-ME.md`) | `replica/screens/` | percorrido em modo Simulação, sem cabo |
| 5 | pesquisa própria do projeto | `docs/PESQUISA.md`, `docs/falhas-4lv.md` | protocolo, grupos e falhas da Marelli 4LV/4SV |

Licença do OldBoard: MIT. Mesmo assim, este clone NÃO lê nem copia o código dele (regra da skill): só o que ele faz.

## O que os usuários relataram (pedido: "corrigir todos os bugs relatados")
[Certo, GitHub em 08/12/2026] Não há nenhum relato de usuário em aberto: 0 issues, 0 PRs, discussões desligadas; o
projeto tem 3 estrelas e 9 versões em 2 dias (21-22/11/2026). Os problemas conhecidos vêm das notas de versão (todos
já consertados pelo autor) e do que eu vi no app no A12. O Univo Injeção nasce evitando todos:

| # | problema | fonte | como o Univo Injeção evita |
| --- | --- | --- | --- |
| P1 | textos cortados/"overflow" em telas pequenas e paisagem baixa | v1.0.1 | uma só orientação (deitado, 1600×720 do A12) + teste de layout no tamanho real |
| P2 | 10 redesenhos/s com o cabo desligado (CPU e bateria) | v1.0.1 | tela só redesenha quando chega leitura; parado = nada |
| P3 | registro gravado a cada linha (I/O) | v1.0.1 | registro em memória, gravado em lote (SQLite em transação) |
| P4 | decodificação errada de grupos (0x02/0xF4 da Simos, MAF) corrigida 4 vezes em 1 dia | v1.2.1–v1.2.4 | fórmulas num só lugar (`carro-dados`) com testes; fórmula desconhecida mostra o número cru, nunca inventa unidade |
| P5 | consumo calculado pelo MAF (débitmetro): o Gol 1.0 4SV NÃO tem MAF (mede pressão do coletor) | README + PESQUISA §6 | consumo pelo tempo de injeção (grupo 002) × rotação × vazão do bico, calibrado a cada tanque cheio |
| P6 | sem perfil para carros brasileiros nem para a 4SV; tudo em francês | S01 | perfil único do Gol 2003 1.0 EA111/4SV, em português |
| P7 | "Autonomia 533 km" e "40/55 L" na tela SEM cabo e sem leitura (valor de ajuste mostrado como medida) | S02 | sem leitura = traço e "sem dado"; estimativa sempre marcada "estimado" |
| P8 | Simulação com valores impossíveis para marcha lenta (coletor 2015 mbar, 23,4 L/h) | S02b | central simulada byte a byte com valores de marcha lenta reais da 4LV (850 rpm, 320 mbar) |
| P9 | atualização automática baixa e instala APK da internet (pede REQUEST_INSTALL_PACKAGES) | v1.1.0, S04c | sem internet no app; atualização só pelo projeto, com hash conferido |
| P10 | apagar falhas e calibrar a borboleta com um toque e um aviso | S03b | "sim" do Rafael por operação, pré-requisitos lidos na central (motor desligado, bateria ≥ 11,5 V), leitura guardada antes |
| P11 | ELM327 não serve (KW1281 puro) | README | idem: só KKL FTDI; o app avisa qual chip achou |

## Pedidos do Rafael para a tela (08/12/2026 ~23h40)
Todo em português do Brasil e muito intuitivo; avisar quando o cabo foi achado e quando o carro foi RECONHECIDO de fato;
antes de cada medida dizer se o motor deve estar LIGADO ou só a ignição (e conferir na central); barra de progresso no
que demora; cada valor explicado como bom / atenção / ruim com a faixa aceitável; zerar o computador de bordo; reler
todos os sensores; velocímetro e conta-giros; tudo que o Gol 1.0 EA111 tiver de medidor. Linhas novas em features.csv.

## Core loop

Ligar o cabo com a ignição ligada e ver, num relance, o que o motor está fazendo e se há algo errado (falhas e valores
fora da faixa, em cor), mais o consumo do trajeto.

## Screens

| ID | screen | route / how to reach | purpose | key components | states seen |
| --- | --- | --- | --- | --- | --- |
| S01 | Escolha do carro | 1ª abertura | escolher o perfil (tema, grupos, fórmulas) | cartões de perfil com logo, botão "Démarrer" | filled (9 perfis), selecionado |
| S02 | Painel | depois de S01 | computador de bordo ao vivo | 2 cartões grandes (consumo, autonomia), 6 casas de sensor com faixa, cartão de trajeto, barra inferior (Cabo USB, Simulação, Pleno, Diagnóstico, Ajustes), legenda azul/verde/vermelho, estado e hora | desconectado (traços), simulação (valores e cores), fora da faixa (borda vermelha/azul) |
| S03 | Diagnóstico e oficina | barra > Diagnostic | falhas, oficina, explorador, registro | exportar relatório, limpar registro, balanço mín/máx do trajeto, ler/apagar falhas, calibrar borboleta (060), zerar adaptações (canal 00), explorar grupo + ler contínuo, blocos de medida (tocar para atribuir ao painel), registro N linhas | vazio ("Aucune donnée", 0 linhas), simulação |
| S04 | Ajustes | barra > ícone | perfil, personalizar painel, tanque, combustível restante, conexão automática, atualizações, memórias | linhas com seta, campos numéricos, chaves | filled |
| S05 | Pleno (tanque cheio) | barra > Plein | marcar tanque cheio para calibrar a autonomia | diálogo | — |
| S06 | Personalizar painel | S04 > Personnaliser / toque longo numa casa | escolher 4 cartões e 15 sensores, 3 predefinições | lista de escolha | (não percorrido) |

## Flows

```
F01 Ver o carro ao vivo
    S02 (conexão automática ao plugar o cabo) -> valores e cores
    happy path clicks: 0 (com conexão automática) / 1 (Cabo USB)
    edge: cabo sem permissão USB, ignição desligada (central não acorda), chip CH340, cabo solta no meio, motor frio
F02 Ler falhas
    S02 -> S03 -> Ler falhas -> lista
    happy path clicks: 2
    edge: nenhuma falha (FF FF 88), falha esporádica, código fora da tabela
F03 Apagar falhas (escrita)
    S03 -> Apagar -> confirmar -> ler de novo
    happy path clicks: 3
    edge: falha volta na hora (defeito presente), motor ligado
F04 Calibrar a borboleta (escrita, grupo 060/098)
    S03 -> Calibrar -> aviso (motor desligado, ignição ligada, sem pisar) -> resultado
    happy path clicks: 2
    edge: "ADP ERROR", bateria fraca, pedal pisado
F05 Explorar um grupo
    S03 -> número do grupo -> Ler contínuo -> tocar num campo para pôr no painel
    happy path clicks: 3
F06 Trajeto e consumo
    S02 -> dirigir -> cartão de trajeto (distância, duração, média, combustível) -> Zerar
    edge: sem velocidade da central, corte de injeção em desaceleração (0,0 L/100)
F07 Tanque cheio
    S02 -> Pleno -> confirmar -> autonomia recalibrada
F08 Exportar relatório
    S03 -> Copiar relatório completo
```

## Components

| component | variants | states | used on |
| --- | --- | --- | --- |
| Cartão grande | consumo, autonomia, velocidade, rotação | sem dado, normal, alto (vermelho) | S02 |
| Casa de sensor | 15 sensores | sem dado (traço), baixo (azul), normal, alto (vermelho); bolinha de estado | S02 |
| Barra segmentada | consumo, tanque | 0–100 % | S02 |
| Barra de ações | 4 botões + ajustes | ativo (azul), normal | S02 |
| Pílula de estado | desconectado, simulação, conectado | — | S02 |
| Botão | primário (azul), contorno, perigo (vermelho) | normal, desativado | S03 |
| Linha de ajuste | seta, campo numérico, chave | on/off | S04 |
| Diálogo de confirmação | aviso de oficina | — | S03, S05 |
| Registro | texto rolável | vazio, N linhas | S03 |

## Inferred data model

```
Perfil      carro (Gol 2003 1.0 EA111), central (Marelli 4SV, endereço 01), tanque_l, vazao_bico_cc_min,
            grupos_do_painel, faixas por sensor
            evidence: S01, S04, README tabela de centrais                       confidence: high
Leitura     instante, grupo, campo, formula, a, b, valor, unidade
            evidence: S03 blocos de medida, PESQUISA §4                       confidence: high
Falha       instante, vag, sae, tipo, esporadica, descricao
            evidence: S03 ler falhas, PESQUISA §7                             confidence: high
Trajeto     inicio, fim, distancia_km, duracao, combustivel_l, media_l100, min/max (rpm, agua, bateria, lambda, borboleta)
            evidence: S02 cartão de trajeto, S03 balanço                      confidence: high
Abastecimento instante, tanque_cheio, litros (opcional), km
            evidence: S05, S04 "carburant restant"                            confidence: medium
Registro    instante, direcao, byte  (modo técnico / sessão gravada)
            evidence: S03 journal                                             confidence: high
```

## Feature matrix

`replica/features.csv`.

## Cannot clone

| what | why | instead |
| --- | --- | --- |
| logos das marcas (VW, Audi, SEAT, Škoda) e temas "OEM" | marcas registradas | ícone próprio em pixel art |
| 9 perfis europeus | não servem ao Gol 4SV | um perfil, do carro do Rafael |
| jauge do combinado (0x17) | o painel do Gol 2003 não fala KW1281 no 0x17 [Provável] | combustível pelo consumo somado + tanque cheio |
| atualização automática pela internet | regra do projeto (só versão conferida) | atualização pelo projeto |

## Size

6 telas, 8 fluxos, 6 entidades. Difícil: (1) USB + linha K no Android sem root (break de 5 baud com tempo certo, FTDI),
(2) consumo sem MAF (calibrar pelo tanque), (3) escrita segura na central. Tamanho: **M** (algumas semanas de
trabalho; o núcleo da linha K já existe com 16 testes). Promessa honesta: a leitura real só se confirma com o cabo no
carro (F0).
