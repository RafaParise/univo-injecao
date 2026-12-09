# Arquitetura: Univo Injeção (clone do OldBoard para o Gol 2003 1.0 EA111 / Marelli 4SV)

Lê `replica/recon.md` e `replica/features.csv`. Substitui a seção 2 do `docs/BLUEPRINT.md` (lá era Tauri + Leptos;
mudou para a casca mais leve que o Rafael já compila, decisão de 08/12/2026, motivos abaixo).

> **Mudou em 08/12/2026 ~23h20 (pedido do Rafael: "faça em rust"):** nada de Java. O app é **100% Rust**:
> `android.app.NativeActivity` (do próprio Android, `hasCode=false`) + crate `univo-injecao` (android-activity + ndk),
> desenho em software num quadro de pixels (pixel art, fonte font8x8 com acentos), copiado para a janela só quando muda.
> USB: a permissão e o descritor virão por JNI chamado do Rust (sem classe Java nossa). APK por `ferramentas/apk.sh`.
> As linhas "Java" da tabela abaixo valem como histórico.

## 1. Stack (uso pessoal, sem servidor, sem internet)

| camada | escolha | por quê |
| --- | --- | --- |
| núcleo | **Rust**: `carro-kline` (KW1281) e `carro-dados` (fórmulas, falhas, consumo, achados) | já existe com 16 testes; o mesmo código roda no PC (CLI) e no celular |
| USB | **usbfs pelo descritor do `UsbDeviceConnection`** (Java pede a permissão e abre; o Rust faz o FTDI por `ioctl` USBDEVFS_CONTROL/BULK) | sem root, sem biblioteca de terceiros; o MESMO driver roda no PC Linux abrindo `/dev/bus/usb/...` (teste com o cabo antes do carro) |
| casca Android | **Java sem Gradle** (`aapt2 + javac + d8 + apksigner`, como `apps/botoes/construir.py`) + `libunivo_injecao.so` (aarch64, NDK 27, como o a12m) por JNI | APK de centenas de KB, abre na hora; Flutter/Tauri pesariam dezenas de MB no A12 (P2 do recon) |
| tela | Views nativas desenhadas à mão (Canvas) em pixel art, preto `#000` e azul `#0078D4`, fonte pixel do sistema do A12 | igual ao resto do celular; nada de WebView |
| banco | **SQLite do Android** (`android.database.sqlite`), arquivo no armazenamento do app | zero dependências; uma tabela por entidade |
| ponte com o univo-core | `am broadcast` explícito (Termux) → receptor `br.univo.injecao/.Ponte`; respostas em `Documents/UnivoInjecao/respostas/<id>.json` | o Termux lê `Documents`; sem rede, sem porta aberta |
| telemetria offline | `Documents/UnivoInjecao/leituras/AAAA-MM-DD.jsonl` (um evento por linha) | o coletor do PC (`univo-telemetria`) importa no `tel.db` como faz com o A12 |
| PC | `carro-diag-cli` (Rust, Linux) com o mesmo núcleo: `ler`, `grupos 1,2,4`, `falhas`, `relatorio --json` (só leitura) | o univo-windows e o univo-core no PC usam o cabo no notebook |

Android 12 (SDK 31) no A12 [Certo: `getprop` em 08/12/2026]; `minSdk 31`, `targetSdk 31`.

## 2. Esquema (SQLite; um usuário, local)

Regras adaptadas: id inteiro, tempos em **milissegundos UTC** (`instante`), sem dono (app de uma pessoa), chaves
estrangeiras com `ON DELETE` decidido, índice em toda coluna de filtro. Arquivo: `replica/schema.sql`.
Acesso: só o app (armazenamento privado); a ponte entrega cópias em JSON, nunca o banco.

## 3. "API": funções do núcleo (JNI) e pedidos da ponte

| chamada | o que faz | quem chama | entrada | saída | fluxo |
| --- | --- | --- | --- | --- | --- |
| `conectar(fd)` | acorda a central 01, lê a identificação | tela Início | descritor USB | JSON `{baud, identificacao[]}` ou erro em português | F01 |
| `lerGrupo(n)` | 0x29 → valores decodificados | painel (laço), explorador | grupo 0–255 | JSON `[{campo, texto, numero, unidade, faixa}]` | F01, F05 |
| `lerFalhas()` | 0x07 → falhas | Saúde | — | JSON `[{vag, sae, tipo, descricao, verificar}]` | F02 |
| `manter()` | ACK de manter viva | laço (≤ 500 ms sem pedido) | — | ok/erro | F01 |
| `encerrar()` | bloco 0x06 | ao sair | — | — | — |
| `simulador()` | abre a central simulada no lugar do cabo | botão Simulação | — | igual a `conectar` | demo |
| `consumo(estado)` | L/h e L/100 km pelo tempo de injeção | painel | rpm, ms, km/h, vazão do bico | JSON | F06 |
| `achados(leituras)` | regras do BLUEPRINT §7 | Saúde, relatório | leituras do último minuto | JSON `[{achado, verificar, certeza, fonte}]` | F02 |
| ponte `estado` | cabo, central, conectado? | univo-core | `{"id","acao":"estado"}` | `respostas/<id>.json` | — |
| ponte `ler_falhas` / `ler_grupos` / `resumo` / `relatorio` | igual às de cima | univo-core | `{"id","acao", "grupos":[1,2,4]}` | idem | — |
| ponte `pedir_teste` | SÓ abre a tela de confirmação | univo-core | `{"acao":"pedir_teste","teste":"apagar_falhas"}` | `{"aguardando_rafael":true}` | F03/F04 |

Escrita (F4, depois): `apagarFalhas(confirmacao)`, `ajusteBasico060(confirmacao)` — a `confirmacao` é um objeto que só a
tela de "sim" cria (o Rafael toca), com pré-requisitos lidos na hora (motor desligado = rpm 0 no grupo 001; bateria
≥ 11,5 V no grupo 004). Nada de codificação, EEPROM, login, imobilizador: não existem no núcleo.

Tarefas de fundo: laço de leitura só com o painel na frente (sem serviço em segundo plano no começo); a gravação de
trajeto começa e para com o carro parado (velocidade 0 lida).

## 4. Partes que mordem

- **Tempo do 5 baud no Android:** o break liga/desliga por `ioctl` com o tempo marcado desde o início (sem acumular);
  medir no celular (tela Teste do cabo) antes do carro. Plano B: byte 0x01 a 5 baud real (o FT232R não desce a 5 baud
  [Certo: divisor máximo 16383 = ~183 baud], então o plano B é só o break).
- **Eco e latência:** latência do FTDI em 1 ms; pacotes IN do FTDI trazem 2 bytes de estado a cada 64 (tirar antes).
- **Permissão USB:** pedir uma vez com filtro do dispositivo FTDI (0403:6001) e CH340 (1A86:7523) no manifesto, para
  abrir sozinho ao plugar.
- **Hub CM512 com carregador:** trocar a energia pode resetar o USB: reconectar sozinho uma vez e avisar.
- **Consumo sem MAF:** L/h = ms_injeção × rpm/2 × 4 bicos × vazão (cc/min) / 60000 … calibrado pelo tanque cheio;
  sempre marcado "estimado" até a 1ª calibração.
- **Fuso e hora:** instantes em UTC no banco; tela em Brasília.
- **Distração:** painel grande e só leitura com o carro andando; nada de toque obrigatório em movimento.
- **Privacidade:** GPS do trajeto desligado por padrão; nada sai do aparelho além do JSON que o Rafael pede.

## 5. Ordem de construção

1. **Fatia vertical (F2a):** driver FTDI usbfs (+ CLI no PC) → `conectar`/`lerGrupo(1)` → tela Início com 3 luzes e o
   grupo 001 em texto, no simulador e no cabo. Telas S02 (mínima). Tabelas `sessao`, `leitura`.
2. **Must (F2b):** painel com todos os grupos da 4SV e cores (S02), Saúde com falhas e achados (S03), consumo e trajeto
   (S02), simulação, ponte com o univo-core, tudo em português. Tabelas `falha`, `trajeto`.
3. **Should (F3):** explorador e bytes crus, relatório, balanço mín/máx, tanque cheio/autonomia (`abastecimento`),
   telemetria `.jsonl`, aviso do chip do cabo.
4. **Escrita com "sim" (F4):** apagar falhas, ajuste básico 060 — só depois da leitura real dos grupos 060/062.
5. **Ajustes do carro real (F0 → todas):** quando o cabo chegar, a sessão gravada vira teste de regressão.
