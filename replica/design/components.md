# Componentes do Univo Injeção (pixel art; tokens em `tokens.json`, constantes em `Tema.java`)

Regras de todos: sem cantos arredondados, sem sombra, sem animação; borda de 2 dp; alvo de toque ≥ 48 dp; cor nunca
sozinha (sempre cor + palavra: "baixo", "normal", "alto"); textos novos em português (nada copiado do OldBoard).
Acessibilidade: cada View com `contentDescription` falado ("Temperatura da água, 92 graus, normal").

```
Cartao (cartão grande)
  variantes  consumo, trajeto, rotacao, saude
  estados    sem dado ("—" + "sem leitura"), estimado (selo "estimado"), normal, alto (borda 4 dp alto), baixo (borda baixo)
  tokens     bg surface, borda border 2 dp, título xs text-muted MAIÚSCULO, valor display text, unidade base text-muted
  a11y       um só nó acessível com título + valor + unidade + estado
  usado em   S02

Casa (casa de sensor)
  variantes  qualquer campo de qualquer grupo (escolhido em S06)
  estados    sem dado (traço), baixo, normal, alto, desatualizado (> 3 s sem leitura: valor em text-muted)
  tokens     bg surface, título xs, valor xl, linha de faixa xs ("normal 80–110 °C"), quadradinho de estado 8 dp
  a11y       toque longo = trocar o sensor (também pelo menu, sem gesto obrigatório)
  usado em   S02

BarraSegmentos
  variantes  consumo (0–20 L/h), tanque (0–100 %)
  estados    0..N segmentos acesos (accent), resto border
  tokens     segmento 8×12 dp, folga 2 dp; desenhada num só Canvas (P2: nada de 78 Views)
  usado em   S02

BarraAcoes (barra de baixo)
  itens      Cabo, Simulação, Tanque cheio, Saúde, Ajustes
  estados    normal, ativo (bg accent, texto on-accent), desativado (text-muted)
  tokens     altura 56 dp, texto sm 700
  usado em   S02

PilulaEstado (topo)
  variantes  sem cabo, sem permissão USB, acordando, conectado (baud), simulação, perdeu a conexão
  tokens     quadradinho de cor + texto xs; cor: text-muted / warning / accent-text / success / accent-text / danger
  usado em   S01, S02

Botao
  variantes  primario (bg accent, texto on-accent), contorno (borda border-input, texto accent-text), perigo (borda danger, texto danger)
  tamanhos   48 dp (único: alvo de toque)
  estados    normal, pressionado (inverte cores), desativado (text-muted, borda border), ocupado ("…" depois do rótulo, rótulo mantido)
  usado em   S01, S03, S04, S05

ConfirmacaoSim (diálogo de escrita na central)
  conteúdo   o que vai acontecer, pré-requisitos lidos na hora (✔/✘ com o valor), "o que fica guardado antes"
  botões     "Não" (contorno, padrão) e "Sim, pode fazer" (perigo) — só habilita com todos os pré-requisitos ✔
  usado em   S03 (F4)

ListaFalhas
  linha      código VAG + SAE (lg accent-text), descrição (base), tipo + "esporádica" (sm text-muted), "verificar: ..." (sm)
  vazio      "Nenhuma falha gravada na central" (success)
  usado em   S03

Achado
  linha      quadradinho de cor por certeza (Certo success, Provável warning, Palpite text-muted) + frase + fonte
  usado em   S03, relatório

LinhaAjuste
  variantes  número (campo), chave liga/desliga, seta (abre tela)
  usado em   S04

Registro (modo técnico)
  fonte      mono xs; "E" accent-text, "R" text; rola até o fim; 2000 linhas no máximo na tela
  usado em   S03
```

Primitivas construídas uma vez, isoladas, na tela "Componentes" do app (Ajustes > Modo técnico > Componentes), com
foto conferida no A12 antes das telas (verificação do sistema de design).
