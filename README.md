<h1 align="center">Univo Injeção — o Gol 2003 lido pelo celular</h1>

<p align="center">
  App Android <b>100% em Rust</b> que lê a central de injeção de um <b>VW Gol 2003 1.0 8V</b> (Magneti Marelli IAW 4SV)
  pelo próprio celular, <b>sem root</b>, com um cabo KKL barato. Tudo em português, em pixel art preto e azul.
</p>

<p align="center">
  <a href="docs/PRIMEIRO-TESTE.md"><b>Primeiro teste</b></a>
  &nbsp;·&nbsp; <a href="docs/PESQUISA.md">Como o carro funciona</a>
  &nbsp;·&nbsp; <a href="docs/falhas-4lv.md">Códigos de falha</a>
  &nbsp;·&nbsp; <a href="docs/UNIVO-INTEGRACAO.md">Telemetria para as IAs</a>
  &nbsp;·&nbsp; <a href="docs/INJECAO-PROPRIA.md">Estudo: injeção programável própria</a>
</p>

---

## O que é

Carro antigo não fala o "OBD" dos leitores comuns: o Gol 2003 conversa com o protocolo **KW1281** da Volkswagen pela
linha K. O app faz tudo sozinho, sem programa de terceiros:

```
celular ── hub USB-C ── cabo KKL 409.1 (chip FTDI FT232R) ── conector de 16 pinos, nos pés do motorista
```

- **Driver do cabo em Rust** (usbfs, sem root): o mesmo trabalho do CD de drivers do cabo, embutido no app.
- **KW1281 completo**: inicialização a 5 baud, eco do cabo de um fio, confirmação byte a byte, leitura de grupos e falhas.
- **Telas**: Início (cabo, carro e central reconhecidos, passo a passo), Painel (rpm, velocidade, água, lambda, bateria),
  Roteiro guiado (motor desligado/ligado, com barra de progresso), Sensores (todos os grupos, faixa boa/atenção/ruim),
  Saúde, Dirigir (com voz), Relatório, **Cuidados** (óleo, câmbio, arrefecimento, freios, pneus... com prazo por km e
  tempo) e Ajustes (calibração do consumo pela bomba).
- **Consumo sem sensor de fluxo**: litros/hora pelo tempo de injeção, calibrado com o tanque cheio.
- **Telemetria** offline no celular e, quando há rede, no coletor do PC para as IAs analisarem. Só o cabo real grava:
  a simulação nunca vira dado.

## Situação

Testado em **simulação** no Galaxy A12 (central simulada com cenário de aquecimento). O primeiro teste com o cabo
e o carro está em [`docs/PRIMEIRO-TESTE.md`](docs/PRIMEIRO-TESTE.md).

## Compilar

Rust com o alvo `aarch64-linux-android` e o NDK; `bash ferramentas/apk.sh` monta o APK sem Gradle (aapt2 + a
biblioteca nativa) e `bash ferramentas/apk.sh instalar` instala pelo adb. Testes: `cargo test`.

## Segurança (vale para tudo)

- **Ler é livre.** Apagar falhas, ajuste básico e teste de atuadores: só com o carro parado e a confirmação na tela.
- **Proibido sempre:** codificar a central, gravar adaptação, mexer em EEPROM/flash ou no imobilizador.
- **Nunca mexer no celular dirigindo.**

## Organização

| Pasta | O que tem |
|---|---|
| `crates/carro-kline` | protocolo KW1281, driver FTDI por usbfs e a central simulada |
| `crates/carro-dados` | fórmulas, nomes e faixas de cada valor, códigos de falha |
| `crates/univo-injecao` | o app: telas, roteiro, diagnóstico, cuidados, voz, telemetria |
| `docs/` | pesquisa, primeiro teste, códigos de falha, integração com as IAs, estudo da injeção programável |
| `conhecimento/` | os dados que explicam as leituras |
| `replica/` | estudo de recursos (inspirado no OldBoard, MIT) e o sistema de design |

Licença GPL-3.0.
