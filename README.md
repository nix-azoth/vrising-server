# V Rising Server

App desktop para Windows para configurar e administrar servidores dedicados de **V Rising**, sem usar terminal nem editar arquivos na mão.

> **Status:** em desenvolvimento. As funcionalidades abaixo são o objetivo do projeto; veja o [roteiro](#roteiro) para saber o que já está pronto.

## Funcionalidades planejadas

- Baixar o SteamCMD e instalar e atualizar o VRising Dedicated Server.
- Editar as configurações por formulários e reiniciar o servidor.
- Agendar mudanças, como PvP em dias específicos, com aviso aos jogadores via RCON.
- Rodar em segundo plano e iniciar junto com o Windows.
- Monitorar CPU e memória de cada servidor.

A primeira versão pode ter um só servidor, mas o código é pensado para vários: cada um com `id`, pasta de dados, portas e processo próprios.

## Stack

- [Tauri](https://tauri.app/) e [Rust](https://www.rust-lang.org/): lógica e integração com o sistema
- [Svelte](https://svelte.dev/): interface
- [Bun](https://bun.sh/): pacotes e scripts

## Desenvolvimento

### Pré-requisitos

- Windows
- [Bun](https://bun.sh/)
- [Rust](https://rustup.rs/)
- Microsoft C++ Build Tools e WebView2 (veja os [pré-requisitos do Tauri](https://tauri.app/start/prerequisites/))

### Rodando o projeto

```sh
bun install
bun run tauri dev
```

### Gerando o instalador

```sh
bun run tauri build
```

## Estrutura

Proposta inicial, sujeita a ajustes:

```
src/                    # interface em Svelte
  lib/components/
  lib/api/              # chamadas invoke() ao Rust, tipadas
  routes/               # servidores, configurações, agenda, monitor
src-tauri/src/
  lib.rs                # registro de comandos e plugins
  commands/             # camada fina entre interface e lógica
  steamcmd/             # baixar, instalar, atualizar
  server/               # iniciar, parar, reiniciar processos
  config/               # ler, validar e gravar os JSON
  scheduler/            # agendamentos
  monitor/              # CPU e memória por processo
  rcon/                 # avisos aos jogadores
```

## Princípios de arquitetura

- A lógica fica no Rust; o Svelte só mostra dados e envia ações.
- Ao salvar um JSON, campos que o app não conhece são preservados.
- Arquivos são gravados de forma atômica, com backup antes de sobrescrever.
- Senhas nunca são registradas em logs.
- O agendador e o monitor continuam rodando com a janela fechada.

## Como o servidor funciona

| Item                                       | Local                                          |
| ------------------------------------------ | ---------------------------------------------- |
| Configurações do host (nome, portas, RCON) | `<dados>/Settings/ServerHostSettings.json`     |
| Regras do jogo                             | `<dados>/Settings/ServerGameSettings.json`     |
| Saves                                      | `<dados>/Saves/`                               |
| Padrões do jogo (não editar)               | `VRisingServer_Data/StreamingAssets/Settings/` |

`<dados>` é a pasta passada ao servidor em `-persistentDataPath`. Variáveis de ambiente `VR_*` e parâmetros de linha de comando têm prioridade sobre os JSON.

O jogo só diferencia dias úteis de fim de semana nos horários de PvP. Para dias específicos, o app precisa trocar o JSON e reiniciar o servidor no dia certo.

## Roteiro

- [ ] Baixar o SteamCMD, instalar o servidor e cadastrá-lo
- [ ] Ler e editar os dois JSON
- [ ] Iniciar, parar e reiniciar
- [ ] Bandeja do sistema e início com o Windows
- [ ] Monitor de recursos
- [ ] Agendador com aviso via RCON

## Referências

- [Instruções oficiais do servidor dedicado](https://github.com/StunlockStudios/vrising-dedicated-server-instructions/blob/master/1.1.x-pc/INSTRUCTIONS.md) (Stunlock Studios)
- [Server Settings](https://vrising.fandom.com/wiki/Server_Settings) (wiki da comunidade, não oficial)
