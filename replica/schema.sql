-- Univo Injeção: banco local (SQLite do Android). Tempos em milissegundos UTC.
PRAGMA foreign_keys = ON;

-- Uma conexão com a central (do acordar ao encerrar).
CREATE TABLE sessao (
  id            INTEGER PRIMARY KEY,
  inicio        INTEGER NOT NULL,
  fim           INTEGER,
  origem        TEXT    NOT NULL CHECK (origem IN ('cabo', 'simulador', 'gravada')),
  baud          INTEGER,
  identificacao TEXT    NOT NULL DEFAULT '',   -- textos dos blocos F6, separados por " | "
  erro          TEXT,                           -- por que acabou, se acabou mal
  CHECK (fim IS NULL OR fim >= inicio)
);
CREATE INDEX sessao_inicio ON sessao (inicio);

-- Cada valor lido de um grupo (um trio fórmula, a, b já decodificado).
CREATE TABLE leitura (
  id        INTEGER PRIMARY KEY,
  sessao_id INTEGER NOT NULL REFERENCES sessao (id) ON DELETE CASCADE,
  instante  INTEGER NOT NULL,
  grupo     INTEGER NOT NULL CHECK (grupo BETWEEN 0 AND 255),
  campo     INTEGER NOT NULL CHECK (campo BETWEEN 1 AND 4),
  formula   INTEGER NOT NULL,
  a         INTEGER NOT NULL,
  b         INTEGER NOT NULL,
  numero    REAL,                               -- NULL para bits e fórmula desconhecida
  unidade   TEXT    NOT NULL DEFAULT ''
);
CREATE INDEX leitura_sessao ON leitura (sessao_id, instante);
CREATE INDEX leitura_grupo  ON leitura (grupo, campo, instante);

-- Falhas lidas (a mesma falha em sessões diferentes = linhas diferentes: histórico).
CREATE TABLE falha (
  id         INTEGER PRIMARY KEY,
  sessao_id  INTEGER NOT NULL REFERENCES sessao (id) ON DELETE CASCADE,
  instante   INTEGER NOT NULL,
  vag        INTEGER NOT NULL,
  tipo       INTEGER NOT NULL,
  esporadica INTEGER NOT NULL CHECK (esporadica IN (0, 1))
);
CREATE INDEX falha_sessao ON falha (sessao_id);
CREATE INDEX falha_vag    ON falha (vag, instante);

-- Trajeto: começa e termina com o carro parado.
CREATE TABLE trajeto (
  id             INTEGER PRIMARY KEY,
  sessao_id      INTEGER REFERENCES sessao (id) ON DELETE SET NULL,
  inicio         INTEGER NOT NULL,
  fim            INTEGER,
  distancia_m    INTEGER NOT NULL DEFAULT 0,
  combustivel_ml INTEGER NOT NULL DEFAULT 0,
  estimado       INTEGER NOT NULL DEFAULT 1 CHECK (estimado IN (0, 1)),  -- 1 até a 1ª calibração pelo tanque
  rpm_max        INTEGER,
  agua_max_dc    INTEGER,                       -- décimos de °C
  bateria_min_mv INTEGER,
  lambda_min_pm  INTEGER,                       -- por mil
  lambda_max_pm  INTEGER,
  CHECK (fim IS NULL OR fim >= inicio)
);
CREATE INDEX trajeto_inicio ON trajeto (inicio);

-- Abastecimentos: o tanque cheio calibra a vazão do bico (consumo estimado -> medido).
CREATE TABLE abastecimento (
  id           INTEGER PRIMARY KEY,
  instante     INTEGER NOT NULL,
  tanque_cheio INTEGER NOT NULL CHECK (tanque_cheio IN (0, 1)),
  litros_ml    INTEGER,                         -- o que a bomba marcou (opcional)
  odometro_km  INTEGER
);
CREATE INDEX abastecimento_instante ON abastecimento (instante);

-- Registro técnico: bytes crus (modo técnico e sessão gravada para teste).
CREATE TABLE registro (
  id        INTEGER PRIMARY KEY,
  sessao_id INTEGER NOT NULL REFERENCES sessao (id) ON DELETE CASCADE,
  t_us      INTEGER NOT NULL,                   -- microssegundos desde o início da sessão
  direcao   TEXT    NOT NULL CHECK (direcao IN ('E', 'R')),
  byte      INTEGER NOT NULL CHECK (byte BETWEEN 0 AND 255)
);
CREATE INDEX registro_sessao ON registro (sessao_id, t_us);

-- Ajustes (chave/valor): vazão do bico, tanque, grupos do painel, faixas próprias.
CREATE TABLE ajuste (
  chave TEXT PRIMARY KEY,
  valor TEXT NOT NULL
);
